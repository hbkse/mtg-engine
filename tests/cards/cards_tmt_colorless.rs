//! Behaviour tests for the colorless Teenage Mutant Ninja Turtles (TMT)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Turtle Van: attacking, a +1/+1 counter on a creature that crewed it,
/// then that creature's +1/+1 counters doubled if it's a Mutant, Ninja or
/// Turtle (a Turtle with one counter already ends with four).
#[test]
fn turtle_van_rewards_the_turtle_that_crewed_it() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[TURTLE_VAN, AMBITIOUS_AUGMENTER])
        .counters(P0, &AMBITIOUS_AUGMENTER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let van = s.find_on_battlefield(P0, &TURTLE_VAN).unwrap();
    let turtle = s.find_on_battlefield(P0, &AMBITIOUS_AUGMENTER).unwrap();
    let crew = ability_index(&s, van, "Crew");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(vec![turtle])];
    let s = resolve_top(&activate(&s, P0, van, crew, vec![], payment).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[van], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(turtle)]));
    assert_eq!(plus_counters(&s, turtle), 4, "(1 + 1) doubled");
}

/// P0's tokens named `name`.
fn tokens(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn charge_counters() -> CounterKind {
    CounterKind::Named("charge".into())
}

/// Chrome Dome: other artifact creatures you control get +1/+0 (not
/// itself, not a non-artifact creature); {5} copies another artifact you
/// control, the token has haste and is sacrificed at the next end step.
#[test]
fn chrome_dome_pumps_and_copies_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROME_DOME, TECHNODROME, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let dome = s.find_on_battlefield(P0, &CHROME_DOME).unwrap();
    let drome = s.find_on_battlefield(P0, &TECHNODROME).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(drome), Some(4));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(dome), Some(1));
    let index = ability_index(&s, dome, "Create a token");
    assert!(
        activate(
            &s,
            P0,
            dome,
            index,
            vec![Target::Object(dome)],
            Payment::from_pool()
        )
        .is_err(),
        "another artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dome,
            index,
            vec![Target::Object(drome)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let copies = tokens(&s, "Technodrome");
    assert_eq!(copies.len(), 1);
    assert!(s.has_keyword(copies[0], Keyword::Haste));
    assert_eq!(s.power(copies[0]), Some(4), "the anthem applies to it too");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(tokens(&s, "Technodrome").is_empty(), "sacrificed");
    assert!(s.find_on_battlefield(P0, &TECHNODROME).is_some());
}

/// Everything Pizza: entering, it finds a basic land for your hand.
#[test]
fn everything_pizza_finds_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[EVERYTHING_PIZZA])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EVERYTHING_PIZZA,
        vec![],
        Payment::from_pool(),
    )));
    let forest = *s
        .player(P0)
        .library
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Everything Pizza's sacrifice: target player gains 3 and draws, each
/// opponent discards, 3 damage to any target, three +1/+1 counters on up
/// to one target creature (with and without that target).
#[test]
fn everything_pizza_does_everything() {
    let base = || {
        let mut sc = Scenario::new()
            .battlefield(P0, &[EVERYTHING_PIZZA, BEAR_CUB])
            .hand(P1, &[FOREST])
            .unknown_library(P0, 2)
            .unknown_library(P1, 2);
        for color in [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ] {
            sc = sc.mana(P0, color, 1);
        }
        sc.mana(P0, ManaType::Colorless, 2).build()
    };
    let s = base();
    let pizza = s.find_on_battlefield(P0, &EVERYTHING_PIZZA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, pizza, "Target player gains 3 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pizza,
            index,
            vec![Target::Player(P0), Target::Player(P1), Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P1).hand.is_empty(), "the opponent discarded");
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(plus_counters(&s, bear), 3);
    assert!(s.find_on_battlefield(P0, &EVERYTHING_PIZZA).is_none());

    let s = base();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pizza,
            index,
            vec![Target::Player(P1), Target::Object(bear), Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(s.player(P1).hand.len(), 2, "drew, now chooses a discard");
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "3 damage");
}

/// Henchbots: entering, it exiles a tapped creature an opponent controls
/// (not an untapped one) until it leaves the battlefield.
#[test]
fn henchbots_exiles_a_tapped_creature_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[HENCHBOTS, LIGHTNING_BOLT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(&s, P0, &HENCHBOTS, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Lions are untapped"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let bots = s.find_on_battlefield(P0, &HENCHBOTS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bots)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), "back");
}

/// Krang: it has its four keywords and grants them to other artifact
/// creatures you control, not to other creatures.
#[test]
fn krang_utrom_warlord_grants_its_keywords_to_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KRANG_UTROM_WARLORD, TECHNODROME, BEAR_CUB])
        .build();
    let krang = s.find_on_battlefield(P0, &KRANG_UTROM_WARLORD).unwrap();
    let drome = s.find_on_battlefield(P0, &TECHNODROME).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for keyword in [
        Keyword::Flying,
        Keyword::Trample,
        Keyword::Indestructible,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(krang, keyword));
        assert!(s.has_keyword(drome, keyword));
        assert!(!s.has_keyword(bear, keyword));
    }
}

/// Omni-Cheese Pizza: it draws a card entering, sacrifices for a mana of
/// any color, or for 3 life.
#[test]
fn omni_cheese_pizza_draws_then_makes_mana_or_life() {
    let s = Scenario::new()
        .hand(P0, &[OMNI_CHEESE_PIZZA])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OMNI_CHEESE_PIZZA,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[OMNI_CHEESE_PIZZA])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pizza = s.find_on_battlefield(P0, &OMNI_CHEESE_PIZZA).unwrap();
    let mana = activate_for_mana(&s, P0, pizza, 1, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(mana.player(P0).mana_pool.total(), 1);
    assert!(mana.find_on_battlefield(P0, &OMNI_CHEESE_PIZZA).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[OMNI_CHEESE_PIZZA])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pizza = s.find_on_battlefield(P0, &OMNI_CHEESE_PIZZA).unwrap();
    let index = ability_index(&s, pizza, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, pizza, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

/// The Ooze: a creature you control with +1/+1 counters leaving makes that
/// many Mutagens; one without counters, or an opponent's, makes none.
#[test]
fn the_ooze_makes_mutagens_for_counters_on_a_creature_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_OOZE, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GOBLIN_BOARDERS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let boarders = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let bolt = |s: &GameState, target: ObjectId| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, bear);
    assert!(s.stack.is_empty(), "no counters, no trigger");
    let s = bolt(&s, boarders);
    assert!(s.stack.is_empty(), "not yours");
    let s = bolt(&s, lions);
    let s = resolve_top(&s);
    assert_eq!(tokens(&s, "Mutagen Token").len(), 2);
}

/// The Ooze's tap ability exiles a card from any graveyard and makes a
/// Mutagen.
#[test]
fn the_ooze_exiles_a_graveyard_card_for_a_mutagen() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_OOZE])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let ooze = s.find_on_battlefield(P0, &THE_OOZE).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, ooze, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ooze,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(tokens(&s, "Mutagen Token").len(), 1);
}

/// Skateboard: entering, it taps target permanent; equipped, a creature
/// gets +1/+0 and haste.
#[test]
fn skateboard_taps_and_speeds_up() {
    let s = Scenario::new()
        .hand(P0, &[SKATEBOARD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SKATEBOARD, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    let board = s.find_on_battlefield(P0, &SKATEBOARD).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Haste));
    let equip = s
        .abilities_of(board)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            board,
            equip,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(2));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

/// Technodrome: at power 3 it can't attack; at 6 it can.
#[test]
fn technodrome_attacks_only_at_power_six() {
    let at_attacks = |counters: u32| {
        let s = Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P0, &[TECHNODROME])
            .counters(P0, &TECHNODROME, CounterKind::PlusOnePlusOne, counters)
            .build();
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let small = at_attacks(0);
    let drome = small.find_on_battlefield(P0, &TECHNODROME).unwrap();
    assert!(
        apply(
            &small,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: drome,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let big = at_attacks(3);
    let drome = big.find_on_battlefield(P0, &TECHNODROME).unwrap();
    let big = attack(&big, P0, &[drome], P1);
    assert!(big.object(drome).unwrap().tapped);
}

/// Technodrome's ability sacrifices another artifact (not itself) to draw
/// and grow.
#[test]
fn technodrome_sacrifices_an_artifact_to_draw_and_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[TECHNODROME, CHROMATIC_SPHERE])
        .unknown_library(P0, 2)
        .build();
    let drome = s.find_on_battlefield(P0, &TECHNODROME).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let index = ability_index(&s, drome, "Sacrifice another artifact");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(drome)];
    assert!(
        activate(&s, P0, drome, index, vec![], payment).is_err(),
        "not itself"
    );
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(sphere)];
    let s = resolve_top(&activate(&s, P0, drome, index, vec![], payment).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&s, drome), 1);
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_none());
}

/// Turtle Blimp: entering, it makes a 2/2 red Mutant; crew 2 makes it a
/// 3/4 flying artifact creature.
#[test]
fn turtle_blimp_makes_a_mutant_and_crews() {
    let s = Scenario::new()
        .hand(P0, &[TURTLE_BLIMP])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TURTLE_BLIMP,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, "Mutant Token").len(), 1);
    let blimp = s.find_on_battlefield(P0, &TURTLE_BLIMP).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.object(blimp).unwrap().card.is_creature());
    let crew = ability_index(&s, blimp, "Crew");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(vec![bear])];
    let s = resolve_top(&activate(&s, P0, blimp, crew, vec![], payment).unwrap());
    assert_eq!(s.power(blimp), Some(3));
    assert!(s.has_keyword(blimp, Keyword::Flying));
}

/// Weather Maker: landfall adds a charge counter; it taps for any color;
/// two counters make {C}{C}; three deal 3 damage (not with fewer).
#[test]
fn weather_maker_charges_up() {
    let s = Scenario::new()
        .battlefield(P0, &[WEATHER_MAKER])
        .hand(P0, &[FOREST])
        .build();
    let maker = s.find_on_battlefield(P0, &WEATHER_MAKER).unwrap();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.object(maker).unwrap().counter(&charge_counters()), 1);
    let blue = activate_for_mana(&s, P0, maker, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(
        activate(&s, P0, maker, 2, vec![], Payment::from_pool()).is_err(),
        "one counter isn't two"
    );

    let s = Scenario::new()
        .battlefield(P0, &[WEATHER_MAKER])
        .counters(P0, &WEATHER_MAKER, charge_counters(), 3)
        .build();
    let maker = s.find_on_battlefield(P0, &WEATHER_MAKER).unwrap();
    let colorless = activate(&s, P0, maker, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(
        colorless.object(maker).unwrap().counter(&charge_counters()),
        1
    );
    let index = ability_index(&s, maker, "3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            maker,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(maker).unwrap().counter(&charge_counters()), 0);
}
