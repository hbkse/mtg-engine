//! Behaviour tests for the blue cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Academy Elite: a counter for each instant and sorcery card in all
/// graveyards; each counter removed draws, then discards.
#[test]
fn academy_elite_counts_instants_and_sorceries_and_loots() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ACADEMY_ELITE, FOREST])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .graveyard(P1, &[DIVINATION, SHOCK, FOREST])
        .library(P0, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &ACADEMY_ELITE, vec![]);
    let elite = bf(&s, P0, &ACADEMY_ELITE);
    assert_eq!(plus(&s, elite), 3);
    let s = use_ability(&s, P0, &ACADEMY_ELITE, "Draw a card", vec![]).unwrap();
    assert_eq!(plus(&s, elite), 2);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some(), "drawn first");
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Muzzio: X is the greatest mana value among the artifacts you control;
/// one artifact card among the top X may enter, the rest go to the bottom.
#[test]
fn muzzio_puts_an_artifact_card_from_the_top_x_onto_the_battlefield() {
    let position = |artifacts: &[OracleId]| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[MUZZIO_VISIONARY_ARCHITECT])
            .battlefield(P0, artifacts)
            // The opponent's don't count.
            .battlefield(P1, &[DARKSTEEL_MYR])
            .library(P0, &[FOREST, IRON_MYR, SOL_RING, HILL_GIANT])
            .build()
    };
    let look = |s: &GameState| {
        resolve_top(
            &use_ability(
                s,
                P0,
                &MUZZIO_VISIONARY_ARCHITECT,
                "Look at the top X",
                vec![],
            )
            .unwrap(),
        )
    };
    // Greatest mana value 2: the Sol Ring third from the top isn't seen.
    let s = look(&position(&[SOL_RING, FOUNTAIN_OF_YOUTH, IRON_MYR]));
    let myr = find_in_library(&s, P0, &IRON_MYR).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let pick = |s: &GameState, id| {
        apply(
            s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&s, forest).is_err(), "not an artifact card");
    assert!(pick(&s, ring).is_err(), "not among the top two");
    let chosen = pick(&s, myr).unwrap();
    assert!(find_in_library(&chosen, P0, &IRON_MYR).is_none());
    assert_eq!(
        chosen
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|&id| chosen.characteristics(id).unwrap().name == "Iron Myr")
            .count(),
        2
    );
    let last = *chosen.player(P0).library.last().unwrap();
    assert_eq!(find_in_library(&chosen, P0, &FOREST), Some(last));
    // Or none: both go to the bottom, in an order of your choice.
    let none = choose(&s, P0, vec![]);
    let none = if none.pending.is_some() {
        choose(&none, P0, vec![myr, forest])
    } else {
        none
    };
    assert_eq!(none.player(P0).library.len(), 4);
    assert_eq!(
        none.player(P0).library.first().copied(),
        find_in_library(&none, P0, &SOL_RING)
    );
}

/// Ruling: with no artifact as it resolves, no card is looked at.
#[test]
fn muzzio_looks_at_nothing_without_an_artifact() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MUZZIO_VISIONARY_ARCHITECT])
        .library(P0, &[IRON_MYR, SOL_RING])
        .build();
    let library = s.player(P0).library.clone();
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &MUZZIO_VISIONARY_ARCHITECT,
            "Look at the top X",
            vec![],
        )
        .unwrap(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library, library);
}

/// Dethrone (702.105a): a +1/+1 counter for attacking the player with the
/// most life, tied included; Marchesa's Infiltrator also draws as it
/// connects, and an opponent can't target Marchesa's Emissary.
#[test]
fn marchesas_rogues_dethrone() {
    let s = plenty(Scenario::new(), P1)
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 3)
        .battlefield(P0, &[MARCHESAS_EMISSARY, MARCHESAS_INFILTRATOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let emissary = bf(&s, P0, &MARCHESAS_EMISSARY);
    let infiltrator = bf(&s, P0, &MARCHESAS_INFILTRATOR);
    let s = attack(&s, P0, &[emissary, infiltrator], P1);
    assert_eq!(s.stack.len(), 2);
    let passed = act(&s, GameAction::pass(P0));
    let bolt = |target| {
        try_cast(
            &passed,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(emissary).is_err());
    assert!(bolt(infiltrator).is_ok());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((plus(&s, emissary), plus(&s, infiltrator)), (1, 1));
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);

    let s = Scenario::new()
        .life(P1, 19)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARCHESAS_EMISSARY])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &MARCHESAS_EMISSARY)], P1);
    assert!(s.stack.is_empty(), "P1 has less life");
}

/// Plea for Power: an extra turn if time gets more votes, else three cards.
#[test]
fn plea_for_power_gives_time_or_knowledge() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PLEA_FOR_POWER])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = play(&s, P0, &PLEA_FOR_POWER, vec![]);
    let time = option(&option(&s, P0, 0), P1, 0);
    assert_eq!(time.player(P0).hand.len(), 0);
    let next = advance_until(&time, |s| s.turn.number == 2);
    assert_eq!(next.turn.active_player, P0);
    let tied = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(tied.player(P0).hand.len(), 3);
    let next = advance_until(&tied, |s| s.turn.number == 2);
    assert_eq!(next.turn.active_player, P1);
}

/// Split Decision: the spell is countered if denial gets more votes, else
/// you copy it, with new targets if you like.
#[test]
fn split_decision_counters_or_copies() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[SPLIT_DECISION])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SPLIT_DECISION, vec![bolt]);
    // Starting with P1, its controller.
    let denied = option(&option(&s, P1, 0), P0, 0);
    assert!(denied.stack.is_empty());
    assert!(denied.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let copied = option(&option(&s, P1, 1), P0, 0);
    let copied = choose_targets(&copied, P1, vec![Target::Player(P0)]);
    let s = resolve_top(&resolve_top(&copied));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}
