//! The order of a graveyard (rules 404.2, 404.3): what looks at it
//! (`Quantity::CardsAboveIt`, `Quantity::CardsBelowIt` and the
//! `ObjectFilter` builders over them), and the owner ordering cards put
//! there at the same time (`Decision::OrderGraveyardCards`), asked only in a
//! game with a card that looks at it (`CardTable::reads_graveyard_order`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(vec![], effect)
}

/// "Return the top creature card of your graveyard to the battlefield."
fn exhume() -> CardDefinition {
    sorcery(
        "Exhume",
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::top_creature_card_of_your_graveyard(),
        )),
    )
}

fn wrath() -> CardDefinition {
    sorcery(
        "Wrath",
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

fn play(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

fn yard(s: &GameState, player: PlayerId) -> Vec<String> {
    s.player(player)
        .graveyard
        .iter()
        .map(|id| face_name(s, *id))
        .collect()
}

/// Who orders which cards.
fn asked(s: &GameState) -> (PlayerId, Vec<String>) {
    match &s.pending {
        Some(Decision::OrderGraveyardCards { player, names, .. }) => (*player, names.clone()),
        other => panic!("expected the order of the cards, got {other:?}"),
    }
}

/// Answers with the cards of these names, the top one first.
fn order(s: &GameState, top_first: &[&str]) -> GameState {
    let Some(Decision::OrderGraveyardCards {
        player,
        cards,
        names,
        ..
    }) = &s.pending
    else {
        panic!("expected the order of the cards, got {:?}", s.pending);
    };
    let ids = top_first
        .iter()
        .map(|n| cards[names.iter().position(|x| x == n).unwrap()])
        .collect();
    choose(s, *player, ids)
}

/// Cards of both players go to two graveyards: each owner orders their own,
/// the active player first (101.4), before the event; the spell itself comes
/// later, on top. A token isn't a card.
#[test]
fn each_owner_orders_their_cards_destroyed_together() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .permanent(
            P0,
            CardDefinition::creature_token("Thopter", &[], &["Thopter"], 1, 1),
        )
        .graveyard(P0, &[FOREST])
        .card_in_hand(P0, wrath())
        .card_in_hand(P0, exhume())
        .build();
    let s = play(&s, "Wrath");
    let (player, mut names) = asked(&s);
    names.sort();
    assert_eq!(player, P0);
    assert_eq!(names, ["Grizzly Bears", "Savannah Lions"]);
    assert_eq!(s.battlefield.len(), 5, "asked before it happens");
    let words = queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Order the cards put into your graveyard");
    let Some(Decision::OrderGraveyardCards { cards, .. }) = &s.pending else {
        unreachable!()
    };
    for bad in [vec![], vec![cards[0]], vec![cards[0], cards[0]]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let both = [
        ["Savannah Lions", "Grizzly Bears"],
        ["Grizzly Bears", "Savannah Lions"],
    ];
    for [top, next] in both {
        let s = order(&s, &[top, next]);
        assert_eq!(asked(&s).0, P1);
        let s = order(&s, &["Grizzly Bears", "Bear Cub"]);
        assert!(s.pending.is_none(), "{:?}", s.pending);
        assert_eq!(yard(&s, P0), ["Forest", next, top, "Wrath"]);
        assert_eq!(yard(&s, P1), ["Bear Cub", "Grizzly Bears"]);
        let s = play(&s, "Exhume");
        let back: Vec<_> = s.permanents().map(|o| face_name(&s, o.id)).collect();
        assert_eq!(back, [top]);
    }
}

/// Nothing in the game looks at the order: nobody is asked.
#[test]
fn nobody_is_asked_when_the_order_cant_matter() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .card_in_hand(P0, wrath())
        .build();
    assert!(!s.card_table.reads_graveyard_order());
    let s = play(&s, "Wrath");
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Worked out from the definitions, one added later included, wherever in
/// a definition it's said: a token's ability in the effect making it.
#[test]
fn the_card_table_knows_whether_an_order_is_looked_at() {
    let reader = CardDefinition::creature_token("Ghoul", &[], &["Zombie"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .bottom_of_graveyard_among(ObjectFilter::card_in_graveyard()),
            )),
        ),
    );
    let maker = sorcery("Maker", Effect::create_tokens(reader, 1));
    let mut s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    assert!(!s.card_table.reads_graveyard_order());
    s.add_card_definitions([maker]);
    assert!(s.card_table.reads_graveyard_order());
}

/// Rules 704.3 / 704.5g: creatures destroyed by one check of state-based
/// actions go at the same time.
#[test]
fn creatures_dying_to_state_based_actions_are_ordered() {
    let sweep = sorcery(
        "Sweep",
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .card_in_hand(P0, sweep)
        .card_in_hand(P0, exhume())
        .build();
    let s = order(&play(&s, "Sweep"), &["Savannah Lions", "Grizzly Bears"]);
    assert!(s.pending.is_none());
    assert_eq!(
        yard(&s, P0),
        ["Sweep", "Grizzly Bears", "Savannah Lions"],
        "the spell left the stack before state-based actions"
    );
}

/// Rules 701.9a / 701.17a: cards discarded or milled by one instruction go
/// at the same time; those of two instructions don't (608.2c).
#[test]
fn cards_discarded_or_milled_together_are_ordered() {
    let mill = |n| Effect::Mill {
        player: PlayerRef::Controller,
        count: Amount::Fixed(n),
    };
    let s = Scenario::new()
        .hand(P0, &[FOREST, SWAMP])
        .library(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(
            P0,
            sorcery(
                "Purge",
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(2)),
                },
            ),
        )
        .card_in_hand(P0, sorcery("Mill two", mill(2)))
        .card_in_hand(
            P0,
            sorcery("Mill twice", Effect::seq(vec![mill(1), mill(1)])),
        )
        .build();
    // The Exhume is in the sideboard: the order may still matter.
    let mut with = s.clone();
    with.players[1].sideboard.push(exhume());
    with.add_card_definitions([exhume()]);

    let milled = play(&with, "Mill two");
    assert_eq!(asked(&milled).1.len(), 2);
    let milled = order(&milled, &["Savannah Lions", "Grizzly Bears"]);
    assert_eq!(
        yard(&milled, P0),
        ["Grizzly Bears", "Savannah Lions", "Mill two"]
    );
    let twice = play(&with, "Mill twice");
    assert!(twice.pending.is_none());
    assert_eq!(
        yard(&twice, P0),
        ["Savannah Lions", "Grizzly Bears", "Mill twice"]
    );

    let discarding = play(&with, "Purge");
    let lands: Vec<ObjectId> = [FOREST, SWAMP]
        .iter()
        .map(|c| discarding.find_in_hand(P0, c).unwrap())
        .collect();
    let discarded = order(&choose(&discarding, P0, lands), &["Forest", "Swamp"]);
    assert_eq!(yard(&discarded, P0), ["Swamp", "Forest", "Purge"]);
}

/// Rule 713.8a: a melded permanent put into a graveyard is two cards there,
/// which its owner orders.
#[test]
fn a_melded_permanents_two_cards_are_ordered() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .card_in_hand(P0, wrath())
        .card_in_hand(P0, exhume())
        .build();
    let s = play(&s, "Wrath");
    let (fang, vanille) = ("Fang, Fearless l'Cie", "Vanille, Cheerful l'Cie");
    for [top, next] in [[fang, vanille], [vanille, fang]] {
        let s = order(&s, &[top, next]);
        assert_eq!(yard(&s, P0), [next, top, "Wrath"]);
    }
}

/// Rule 404.2: the top creature card, whatever lies above it that isn't one;
/// the bottom card; each graveyard on its own.
#[test]
fn the_top_creature_card_and_the_bottom_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SWAMP, GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let matching = |filter: ObjectFilter| -> Vec<String> {
        s.objects_matching(&filter, P0, None)
            .iter()
            .map(|id| face_name(&s, *id))
            .collect()
    };
    let any = ObjectFilter::card_in_graveyard;
    assert_eq!(
        matching(ObjectFilter::top_creature_card_of_your_graveyard()),
        ["Savannah Lions"]
    );
    assert_eq!(
        matching(any().you_own().top_of_graveyard_among(any())),
        ["Forest"]
    );
    let mut bottoms = matching(any().bottom_of_graveyard_among(any()));
    bottoms.sort();
    assert_eq!(bottoms, ["Bear Cub", "Swamp"]);
}

/// Rules 608.2n / 608.2c: a spell goes to the graveyard once its
/// instructions are done, the choices a permanent it puts onto the
/// battlefield enters with included: above what those put there.
#[test]
fn what_a_permanent_enters_with_goes_below_the_spell() {
    let vale = CardDefinition::land(OracleId::new("test-vale"), "Test Vale").with_ability(
        Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .tapped(false),
            2,
        ),
    );
    let rise = sorcery(
        "Rise",
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )),
            Effect::gain_life(1),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SWAMP, ISLAND])
        .card_in_graveyard(P0, vale)
        .card_in_hand(P0, rise)
        .card_in_hand(P0, exhume())
        .build();
    let s = play(&s, "Rise");
    let Some(Decision::EnterOnlyIf { .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(s.player(P0).life, 20, "the next instruction waits");
    let land = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let s = choose(&s, P0, vec![land(&FOREST), land(&SWAMP)]);
    let s = order(&s, &["Forest", "Swamp"]);
    assert_eq!(yard(&s, P0), ["Swamp", "Forest", "Rise"]);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.priority, Some(P0));
    assert!(s.find_on_battlefield_named(P0, "Test Vale").is_some());
}

/// Rules 704.3 / 704.5j: what the legend rule puts into a graveyard goes
/// together with what else the same check does.
#[test]
fn the_legend_rule_is_ordered_with_the_rest_of_its_check() {
    let legend = || {
        CardDefinition::creature(OracleId::new("test-legend"), "Hero", "{0}", &["Elf"], 1, 9)
            .legendary()
    };
    let sweep = sorcery(
        "Sweep",
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .permanent(P0, legend())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, legend())
        .card_in_hand(
            P0,
            sorcery(
                "Both",
                Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Matching(
                        ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Creature),
                    )),
                    sweep.spell_ability().unwrap().effect.clone(),
                ]),
            ),
        )
        .card_in_hand(P0, exhume())
        .build();
    let s = play(&s, "Both");
    let Some(Decision::LegendRule { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = order(
        &choose(&s, P0, vec![candidates[1]]),
        &["Hero", "Grizzly Bears"],
    );
    assert_eq!(yard(&s, P0), ["Both", "Grizzly Bears", "Hero"]);
    assert!(s.object(candidates[1]).unwrap().is_on_battlefield());
}
