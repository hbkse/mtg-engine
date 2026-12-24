//! Descending (rule 700.11): a player descends whenever a permanent card is
//! put into their graveyard from anywhere (`GameEvent::Descended`), judged
//! by the card as it arrived there; "if you descended this turn" and "the
//! number of times you descended this turn" look back at those events
//! (`Condition::descended_this_turn`, `Amount::times_descended_this_turn`),
//! whether or not the cards are still there.

use crate::cards::ids::{GRIZZLY_BEARS, LIGHTNING_BOLT};
use crate::common::*;
use mtg_engine::*;

fn sorcery(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(vec![], effect)
}

fn bear(id: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{0}", &["Bear"], 2, 2)
}

/// "Gain 1 life for each time you descended this turn; gain 100 more if you
/// descended at all."
fn check() -> CardDefinition {
    sorcery(
        "Check",
        Effect::Sequence(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::times_descended_this_turn(),
            },
            Effect::If {
                condition: Condition::descended_this_turn(),
                then: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(100),
                }),
                otherwise: None,
            },
        ]),
    )
}

fn cast_and_resolve(s: &GameState, player: PlayerId, card: &str) -> GameState {
    let card = s.find_in_hand(player, &OracleId::new(card)).unwrap();
    resolve_top(&cast_from(s, player, card, vec![], Payment::from_pool()).unwrap())
}

/// Rule 700.11: a permanent card put into your graveyard from the
/// battlefield or from your hand each count; a token dying and an instant
/// card don't; a card that has left the graveyard since still counts.
#[test]
fn descending_counts_permanent_cards_put_into_your_graveyard_from_anywhere() {
    let instant = CardDefinition::instant(OracleId::new("Shock"), "Shock", "{0}")
        .spell(vec![], Effect::Sequence(vec![]));
    let mut token = bear("Bear Token");
    token.is_token = true;
    let setup = sorcery(
        "Setup",
        Effect::Sequence(vec![
            // The creature card on the battlefield and the token die.
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // A creature card and an instant card are discarded.
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(2)),
            },
            // The Bear cards leave the graveyard again.
            Effect::Exile {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().subtype("Bear")),
                until_source_leaves: false,
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, bear("Dying Bear"))
        .permanent(P0, token)
        .card_in_hand(P0, setup)
        .card_in_hand(P0, bear("Discarded Bear"))
        .card_in_hand(P0, instant)
        .card_in_hand(P0, check())
        .build();
    let s = cast_and_resolve(&s, P0, "Setup");
    let discards: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|&c| s.object(c).unwrap().card.name != "Check")
        .collect();
    let s = choose(&s, P0, discards);
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|&c| s.object(c).unwrap().card.name != "Dying Bear"),
        "the Bear cards were exiled"
    );
    let life = s.player(P0).life;
    let s = cast_and_resolve(&s, P0, "Check");
    // Two permanent cards: the dead Bear and the discarded one.
    assert_eq!(s.player(P0).life, life + 2 + 100);
}

/// Rule 700.11: a creature card an opponent owns put into their graveyard
/// is their descent, not yours.
#[test]
fn descending_is_about_the_graveyard_the_card_goes_to() {
    let kill = sorcery(
        "Kill",
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P1, bear("Their Bear"))
        .card_in_hand(P0, kill)
        .card_in_hand(P0, check())
        .build();
    let s = cast_and_resolve(&s, P0, "Kill");
    let life = s.player(P0).life;
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, life);
}

/// Rule 700.11: nothing put into your graveyard, no descent; a permanent
/// card a `Scenario` puts into the graveyard "this turn" counts.
#[test]
fn a_position_records_permanent_cards_put_into_a_graveyard_this_turn() {
    let s = Scenario::new()
        .card_in_hand(P0, check())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, 20, "put there before this turn");
    let s = Scenario::new()
        .card_in_hand(P0, check())
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .build();
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, 20 + 1 + 100);
}

/// Rules 700.11 / 608.2h: "a creature card was put into your graveyard from
/// anywhere this turn" is a descent with a creature card, judged as it is,
/// or last was, in the graveyard: a land that was a creature on the
/// battlefield isn't one, and a creature that had lost the type is.
#[test]
fn a_descent_is_judged_by_the_card_in_the_graveyard() {
    let becomes = |types: CharacteristicChanges| Effect::Continuous {
        what: Objects::Matching(ObjectFilter::permanent()),
        kind: ContinuousEffectKind::Characteristics(types),
        until_end_of_turn: true,
    };
    let creature = || CharacteristicChanges {
        add_types: vec![CardType::Creature],
        set_base_pt: Some((1, 1)),
        ..Default::default()
    };
    let artifact = || CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        ..Default::default()
    };
    let land = || CardDefinition::land(OracleId::new("Land"), "Land");
    let gained = |permanent: CardDefinition, changes: CharacteristicChanges, leaves: bool| {
        let mut steps = vec![
            becomes(changes),
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
        ];
        if leaves {
            steps.push(Effect::Exile {
                what: Objects::Matching(ObjectFilter::card_in_graveyard()),
                until_source_leaves: false,
            });
        }
        let creature_card = ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature);
        let asks = Effect::If {
            condition: Condition::happened_this_turn(
                EventFilter::descended(Who::You).object(creature_card),
            ),
            then: Box::new(Effect::gain_life(1)),
            otherwise: None,
        };
        let s = Scenario::new()
            .permanent(P0, permanent)
            .card_in_hand(P0, sorcery("Setup", Effect::Sequence(steps)))
            .card_in_hand(P0, sorcery("Asks", asks))
            .build();
        let s = cast_and_resolve(&s, P0, "Setup");
        assert!(s.battlefield.is_empty());
        cast_and_resolve(&s, P0, "Asks").player(P0).life - 20
    };
    for leaves in [false, true] {
        assert_eq!(gained(bear("Bear"), creature(), leaves), 1);
        assert_eq!(gained(land(), creature(), leaves), 0);
        assert_eq!(gained(bear("Bear"), artifact(), leaves), 1);
    }
}
