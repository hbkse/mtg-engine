//! Rule 101.4: when several players make choices and take actions at the
//! same time, each chooses in APNAP order, knowing the choices made before
//! (101.4b), then the actions happen simultaneously.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// "Each player discards a card. You gain 1 life for each card discarded
/// this way."
fn mind_tax() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-mind-tax"), "Test Mind Tax", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(Amount::Fixed(1)),
            }
            .named("discarded"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("discarded"),
            },
        ]),
    )
}

fn cast_mind_tax(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Mind Tax").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// Rule 101.4: each player chooses in APNAP order; the chosen cards stay
/// in hand until the last player has chosen, then all are discarded at
/// once, and "discarded this way" counts every player's.
#[test]
fn each_player_discards_at_the_same_time() {
    let s = Scenario::new()
        .card_in_hand(P0, mind_tax())
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[MOUNTAIN, SWAMP])
        .build();
    let s = cast_mind_tax(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Discard { count: 1, .. },
            ..
        })
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    assert!(
        s.player(P0).hand.contains(&forest),
        "101.4: not discarded before every player has chosen"
    );
    let mountain = s.find_in_hand(P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).life, 22, "both cards discarded this way");
}

/// Rule 101.4: with nothing to choose (each hand no bigger than the
/// count), the discards still happen together.
#[test]
fn each_player_discards_without_a_choice_together() {
    let s = Scenario::new()
        .card_in_hand(P0, mind_tax())
        .hand(P0, &[FOREST])
        .hand(P1, &[MOUNTAIN])
        .build();
    let s = cast_mind_tax(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 101.4 / 603.2c: the discards are one event, so "whenever one or
/// more cards are discarded" triggers once.
#[test]
fn simultaneous_discards_trigger_a_one_or_more_ability_once() {
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-discard-watcher"),
        "Test Discard Watcher",
        "{0}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::discarded(Who::Any)),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever one or more cards are discarded, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, mind_tax())
        .hand(P0, &[FOREST])
        .hand(P1, &[MOUNTAIN])
        .build();
    let s = cast_mind_tax(&s);
    assert_eq!(s.stack.len(), 1, "one trigger");
}

/// Rule 101.4: a random discard by each player: the cards are picked, then
/// all discarded together.
#[test]
fn each_player_discards_at_random_together() {
    let card = CardDefinition::sorcery(OracleId::new("test-random-tax"), "Test Random Tax", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DiscardAtRandom {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                }
                .named("discarded"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("discarded"),
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[MOUNTAIN, SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Random Tax").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 101.4: "discard those cards" of several players is one event too:
/// "whenever one or more cards are discarded" triggers once, and "discarded
/// this way" counts every player's.
#[test]
fn chosen_cards_of_several_players_are_discarded_together() {
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-discard-watcher"),
        "Test Discard Watcher",
        "{0}",
    )
    .with_ability(Ability::triggered(
        Trigger::OneOrMore(EventFilter::discarded(Who::Any)),
        vec![],
        Effect::gain_life(1),
    ));
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DiscardObjects(Objects::Matching(ObjectFilter::card_in_hand()))
                .named("discarded"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("discarded"),
            },
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, purge)
        .hand(P0, &[FOREST])
        .hand(P1, &[MOUNTAIN, SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
    assert_eq!(s.player(P0).life, 23, "three cards discarded this way");
    assert_eq!(s.stack.len(), 1, "one trigger");
}

/// Rules 101.4 / 614.1: what players sacrifice and discard "discard a card or
/// sacrifice a permanent" goes at once: a trigger on one or more cards put
/// into graveyards happens once, and a permanent sacrificed still replaces
/// what happens to the card discarded with it.
#[test]
fn a_permanent_sacrificed_as_another_player_discards() {
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard)),
            vec![],
            Effect::gain_life(1),
        ));
    let peace = CardDefinition::enchantment(OracleId::new("peace"), "Peace", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any),
            },
            instead: Instead::Exile,
        }),
    );
    let toll = |of: &str| {
        let what = ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().named(of),
            ObjectFilter::card_in_hand().with_type(CardType::Land),
        ]);
        CardDefinition::sorcery(OracleId::new("toll"), "Toll", "{0}")
            .spell(vec![], Effect::SacrificeOrDiscard(Objects::Matching(what)))
    };
    let game = |sacrificed: CardDefinition, discarded: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, toll(&sacrificed.name))
            .permanent(P0, sacrificed)
            .hand(P1, discarded)
            .build();
        let card = s.find_in_hand_named(P0, "Toll").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let rock = || CardDefinition::artifact(OracleId::new("rock"), "Rock", "{0}");
    let s = game(peace, &[FOREST]);
    assert!(s.player(P1).graveyard.is_empty(), "exiled as well");
    assert_eq!(
        s.exile.len(),
        2,
        "Peace and the Forest, not the sorcery after them"
    );
    let s = game(rock(), &[FOREST]);
    assert!(s.find_in_graveyard_named(P0, "Rock").is_some());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // One for the two of them, one for the sorcery itself.
    assert_eq!(s.stack.len(), 2);
    let s = game(rock(), &[]);
    assert!(s.find_in_graveyard_named(P0, "Rock").is_some());
}

/// Rules 101.4 / 121.2c: "each player may draw a card": the second player
/// decides before the first has drawn, then those who chose to draw do.
#[test]
fn each_player_decides_before_anyone_draws() {
    let offer = CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}").spell(
        vec![],
        Effect::each_chooses(
            PlayerRef::EachPlayer,
            Effect::Optional {
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(1),
                }),
            },
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, offer)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Offer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let hands = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    let s = option(&s, P0, 1);
    assert_eq!(hands(&s), [0, 0], "P1 hasn't chosen yet");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    assert_eq!(hands(&option(&s, P1, 1)), [1, 1]);
    assert_eq!(hands(&option(&s, P1, 0)), [1, 0]);
}
