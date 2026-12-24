//! Behaviour tests for the green Adventures in the Forgotten Realms (AFR) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn pt_of(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn in_hand_named(s: &GameState, player: PlayerId, name: &str) -> bool {
    s.player(player)
        .hand
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

// ---------------------------------------------------------------------------
// Cards

/// Bulette: a counter at your end step if a creature died this turn.
#[test]
fn bulette_grows_if_a_creature_died() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BULETTE])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let bulette = s.find_on_battlefield(P0, &BULETTE).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    let s = through_end_step(&s);
    assert_eq!(counters(&s, bulette), 1);
    let quiet = through_end_step(&build());
    assert_eq!(counters(&quiet, bulette), 0);
}

/// Bull's Strength: +2/+2, trample, and untap.
#[test]
fn bulls_strength_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BULLS_STRENGTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &BULLS_STRENGTH, vec![Target::Object(bears)]);
    assert_eq!(pt_of(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Choose Your Weapon: double a creature's P/T, or 5 damage to a flier.
#[test]
fn choose_your_weapon_has_two_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .hand(P0, &[CHOOSE_YOUR_WEAPON])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let doubled = settle(&cast_mode(
        &s,
        P0,
        &CHOOSE_YOUR_WEAPON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(pt_of(&doubled, bears), (Some(4), Some(4)));
    let archery = settle(&cast_mode(
        &s,
        P0,
        &CHOOSE_YOUR_WEAPON,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(archery.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let refused = apply(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &CHOOSE_YOUR_WEAPON).unwrap())
            .targets(vec![Target::Object(giant)])
            .mode(Some(1))
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a creature with flying only");
}

/// Circle of Dreams Druid: {G} for each creature you control.
#[test]
fn circle_of_dreams_druid_taps_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRCLE_OF_DREAMS_DRUID, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let druid = s.find_on_battlefield(P0, &CIRCLE_OF_DREAMS_DRUID).unwrap();
    let s = activate(&s, P0, druid, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Circle of the Moon Druid: a 4/2 Bear during your turn.
#[test]
fn circle_of_the_moon_druid_is_a_bear_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CIRCLE_OF_THE_MOON_DRUID])
        .build();
    let druid = s
        .find_on_battlefield(P0, &CIRCLE_OF_THE_MOON_DRUID)
        .unwrap();
    assert_eq!(pt_of(&s, druid), (Some(4), Some(2)));
    let c = s.characteristics(druid).unwrap();
    assert!(c.has_subtype("Bear"));
    assert!(!c.has_subtype("Druid"), "loses its other creature types");
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CIRCLE_OF_THE_MOON_DRUID])
        .build();
    let druid = theirs
        .find_on_battlefield(P0, &CIRCLE_OF_THE_MOON_DRUID)
        .unwrap();
    assert_eq!(pt_of(&theirs, druid), (Some(2), Some(4)));
    assert!(theirs.characteristics(druid).unwrap().has_subtype("Druid"));
}

/// Compelled Duel: +3/+3 and must be blocked if able.
#[test]
fn compelled_duel_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[COMPELLED_DUEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &COMPELLED_DUEL, vec![Target::Object(bears)]);
    assert_eq!(pt_of(&s, bears), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "must block it");
    let _ = lions;
}

/// Dire Wolf Prowler: +2/+2 and haste, once each turn.
#[test]
fn dire_wolf_prowler_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_WOLF_PROWLER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wolf = s.find_on_battlefield(P0, &DIRE_WOLF_PROWLER).unwrap();
    let i = ability_index(&s, wolf, "gains haste");
    let s = settle(&activate(&s, P0, wolf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt_of(&s, wolf), (Some(4), Some(4)));
    assert!(s.has_keyword(wolf, Keyword::Haste));
    assert!(
        activate(&s, P0, wolf, i, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Elturgard Ranger: reach and a Wolf token.
#[test]
fn elturgard_ranger_brings_a_wolf() {
    let s = Scenario::new()
        .hand(P0, &[ELTURGARD_RANGER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_and_settle(&s, &ELTURGARD_RANGER, vec![]);
    let ranger = s.find_on_battlefield(P0, &ELTURGARD_RANGER).unwrap();
    assert!(s.has_keyword(ranger, Keyword::Reach));
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    assert_eq!(pt_of(&s, wolf), (Some(2), Some(2)));
}

/// Green Dragon: damaged opposing creatures are destroyed this turn.
#[test]
fn green_dragon_destroys_creatures_that_are_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GREEN_DRAGON, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &GREEN_DRAGON, vec![]);
    let pinged = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert!(pinged.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let _ = bears;
}

/// Hill Giant Herdgorger: gain 3 life.
#[test]
fn hill_giant_herdgorger_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[HILL_GIANT_HERDGORGER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_and_settle(&s, &HILL_GIANT_HERDGORGER, vec![]);
    assert_eq!(s.player(P0).life, 23);
}

/// Hunter's Mark: pump and bite; cheaper against a blue permanent.
#[test]
fn hunters_mark_bites_and_is_cheaper_against_blue() {
    let build = |theirs: OracleId| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[theirs])
            .hand(P0, &[HUNTERS_MARK])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build(SAVANNAH_LIONS);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cast_it = |s: &GameState, theirs: ObjectId| {
        try_cast(
            s,
            P0,
            &HUNTERS_MARK,
            vec![Target::Object(bears), Target::Object(theirs)],
            Payment::from_pool(),
        )
    };
    assert!(
        cast_it(&s, lions).is_err(),
        "full price against a white creature"
    );
    let mut full = build(SAVANNAH_LIONS);
    full.player_mut(P0).mana_pool.add(ManaType::Green, 3);
    let full = settle(&cast_it(&full, lions).unwrap());
    assert!(full.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(pt_of(&full, bears), (Some(3), Some(3)));
    let blue = build(CORAL_MERFOLK);
    let scout = blue.find_on_battlefield(P1, &CORAL_MERFOLK).unwrap();
    let blue = settle(&cast_it(&blue, scout).unwrap());
    assert!(blue.find_on_battlefield(P1, &CORAL_MERFOLK).is_none());
}

/// Inspiring Bard: +2/+2 or gain 3.
#[test]
fn inspiring_bard_has_two_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[INSPIRING_BARD])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &INSPIRING_BARD, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    assert_eq!(pt_of(&s, bears), (Some(4), Some(4)));
    let s = settle(&cast(
        &build(),
        P0,
        &INSPIRING_BARD,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.player(P0).life, 23);
}

/// Instrument of the Bards: harmony counters; fetches a creature of that mana value.
#[test]
fn instrument_of_the_bards_fetches_by_harmony_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[INSTRUMENT_OF_THE_BARDS])
        .counters(P0, &INSTRUMENT_OF_THE_BARDS, named_counter("harmony"), 2)
        .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let instrument = s.find_on_battlefield(P0, &INSTRUMENT_OF_THE_BARDS).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, instrument, "Search your library");
    let s = settle(&activate(&s, P0, instrument, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 only"
    );
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        permanents_named(&s, P0, "Treasure Token"),
        0,
        "not legendary"
    );
}

fn named_counter(name: &str) -> CounterKind {
    CounterKind::Named(name.to_string())
}

/// Instrument of the Bards puts a harmony counter at upkeep, if you want.
#[test]
fn instrument_of_the_bards_adds_a_counter_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[INSTRUMENT_OF_THE_BARDS])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let instrument = s.find_on_battlefield(P0, &INSTRUMENT_OF_THE_BARDS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(
        s.object(instrument)
            .unwrap()
            .counter(&named_counter("harmony")),
        1
    );
}

/// Long Rest: X cards with different mana values; eight or more restores life.
#[test]
fn long_rest_returns_cards_with_different_mana_values() {
    let s = Scenario::new()
        .hand(P0, &[LONG_REST])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .life(P0, 5)
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &LONG_REST).unwrap();
    let cast_x2 = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_x2(vec![bears, lions]).is_err(),
        "Bears and Bear Cub share a mana value"
    );
    let done = settle(&cast_x2(vec![bears, giant]).unwrap());
    assert!(done.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(done.player(P0).life, 5, "fewer than eight");
    assert!(
        done.exile
            .iter()
            .any(|id| done.object(*id).unwrap().card.name == "Long Rest")
    );
}

/// Long Rest with eight cards sets life to the starting total.
#[test]
fn long_rest_with_eight_cards_restores_life() {
    let gy = [
        FOREST,
        SAVANNAH_LIONS,
        GRIZZLY_BEARS,
        SOULREAPER_OF_MOGIS,
        HILL_GIANT,
        SERRA_ANGEL,
        HILL_GIANT_HERDGORGER,
        TREESHAKER_CHIMERA,
    ];
    let s = Scenario::new()
        .hand(P0, &[LONG_REST])
        .graveyard(P0, &gy)
        .life(P0, 5)
        .mana(P0, ManaType::Green, 11)
        .build();
    let card = s.find_in_hand(P0, &LONG_REST).unwrap();
    let targets: Vec<Target> = gy
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(targets)
            .x(8)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.player(P0).hand.len(), 8);
    assert_eq!(s.player(P0).life, 20);
}

/// Lurking Roper: stays tapped until you gain life.
#[test]
fn lurking_roper_untaps_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[LURKING_ROPER])
        .battlefield(P0, &[HILL_GIANT_HERDGORGER])
        .build();
    let roper = s.find_on_battlefield(P0, &LURKING_ROPER).unwrap();
    assert!(s.object(roper).unwrap().tapped);
    let s = Scenario::new()
        .battlefield_tapped(P0, &[LURKING_ROPER])
        .hand(P0, &[HILL_GIANT_HERDGORGER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let roper = s.find_on_battlefield(P0, &LURKING_ROPER).unwrap();
    let s = cast_and_settle(&s, &HILL_GIANT_HERDGORGER, vec![]);
    assert!(!s.object(roper).unwrap().tapped);
}

/// Neverwinter Dryad: sacrifice for a tapped Forest.
#[test]
fn neverwinter_dryad_fetches_a_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[NEVERWINTER_DRYAD])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let dryad = s.find_on_battlefield(P0, &NEVERWINTER_DRYAD).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = settle(&activate(&s, P0, dryad, 0, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Forest only"
    );
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &NEVERWINTER_DRYAD).is_none());
}

/// Old Gnawbone: Treasures for combat damage dealt to a player.
#[test]
fn old_gnawbone_makes_treasures_equal_to_the_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OLD_GNAWBONE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(permanents_named(&s, P0, "Treasure Token"), 2);
}

/// Owlbear: trample; draws a card.
#[test]
fn owlbear_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[OWLBEAR])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_and_settle(&s, &OWLBEAR, vec![]);
    let bear = s.find_on_battlefield(P0, &OWLBEAR).unwrap();
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Prosperous Innkeeper: a Treasure, and life for other creatures entering.
#[test]
fn prosperous_innkeeper_makes_a_treasure_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[PROSPEROUS_INNKEEPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_and_settle(&s, &PROSPEROUS_INNKEEPER, vec![]);
    assert_eq!(permanents_named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.player(P0).life, 20, "it doesn't trigger itself");
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P0).life, 21);
}

/// Purple Worm: costs {2} less after a creature died; ward {2}.
#[test]
fn purple_worm_is_cheaper_after_a_death() {
    let build = |bolt: bool| {
        let mut s = Scenario::new()
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[PURPLE_WORM, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        if bolt {
            let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
            s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
        }
        s.player_mut(P0).mana_pool.add(ManaType::Green, 5);
        s
    };
    assert!(
        try_cast(
            &build(false),
            P0,
            &PURPLE_WORM,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &build(true),
        P0,
        &PURPLE_WORM,
        vec![],
        Payment::from_pool(),
    ));
    let worm = s.find_on_battlefield(P0, &PURPLE_WORM).unwrap();
    assert_eq!(pt_of(&s, worm), (Some(8), Some(7)));
}

/// Ranger Class: a Wolf; counters when you attack; cast creatures from the top.
#[test]
fn ranger_class_runs_its_three_levels() {
    let s = Scenario::new()
        .hand(P0, &[RANGER_CLASS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &RANGER_CLASS, vec![]);
    assert_eq!(permanents_named(&s, P0, "Wolf Token"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[RANGER_CLASS, GRIZZLY_BEARS])
        .class_level(P0, &RANGER_CLASS, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        answer_targets(&s, vec![Target::Object(bears)])
    } else {
        s
    };
    assert_eq!(counters(&s, bears), 1);

    let s = Scenario::new()
        .battlefield(P0, &[RANGER_CLASS])
        .class_level(P0, &RANGER_CLASS, 3)
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s.player(P0).library[0];
    let s = cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "cast from the top"
    );
}

/// Ranger's Longbow: +2/+1 and reach.
#[test]
fn rangers_longbow_boosts_and_grants_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &RANGERS_LONGBOW, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt_of(&s, bears), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Reach));
}

/// Scaled Herbalist: put a land from hand onto the battlefield.
#[test]
fn scaled_herbalist_puts_a_land_in_play() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALED_HERBALIST])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let herbalist = s.find_on_battlefield(P0, &SCALED_HERBALIST).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&activate(&s, P0, herbalist, 0, vec![], Payment::default()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Spoils of the Hunt: +1/+0 per Treasure mana, then bite.
#[test]
fn spoils_of_the_hunt_counts_treasure_mana() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, MIMIC])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SPOILS_OF_THE_HUNT])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mimic = s.find_on_battlefield(P0, &MIMIC).unwrap();
    let i = ability_index(&s, mimic, "Add one mana of any color");
    let with_treasure =
        activate_for_mana(&s, P0, mimic, i, Payment::default(), ManaType::Green).unwrap();
    let with_treasure = settle(&cast(
        &with_treasure,
        P0,
        &SPOILS_OF_THE_HUNT,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        with_treasure.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "3 power is lethal"
    );
    assert_eq!(pt_of(&with_treasure, bears), (Some(3), Some(2)));
    // Without Treasure mana: 2 damage doesn't kill a 3/3.
    let mut plain = build();
    plain.player_mut(P0).mana_pool.add(ManaType::Green, 1);
    let plain = settle(&cast(
        &plain,
        P0,
        &SPOILS_OF_THE_HUNT,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(plain.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(plain.object(giant).unwrap().damage, 2);
}

/// The Tarrasque: haste and ward only if cast; fights when it attacks.
#[test]
fn the_tarrasque_has_haste_and_ward_if_cast() {
    let s = Scenario::new().battlefield(P0, &[THE_TARRASQUE]).build();
    let placed = s.find_on_battlefield(P0, &THE_TARRASQUE).unwrap();
    assert!(!s.has_keyword(placed, Keyword::Haste), "not cast");
    let s = Scenario::new()
        .hand(P0, &[THE_TARRASQUE])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = cast_and_settle(&s, &THE_TARRASQUE, vec![]);
    let tarrasque = s.find_on_battlefield(P0, &THE_TARRASQUE).unwrap();
    assert!(s.has_keyword(tarrasque, Keyword::Haste));
}

/// The Tarrasque fights target creature defending player controls when it attacks.
#[test]
fn the_tarrasque_fights_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_TARRASQUE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let tarrasque = s.find_on_battlefield(P0, &THE_TARRASQUE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[tarrasque], P1);
    let s = answer_targets(&s, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Underdark Basilisk: deathtouch.
#[test]
fn underdark_basilisk_has_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERDARK_BASILISK])
        .build();
    let b = s.find_on_battlefield(P0, &UNDERDARK_BASILISK).unwrap();
    assert!(s.has_keyword(b, Keyword::Deathtouch));
}

/// Wild Shape: three base-P/T transformations.
#[test]
fn wild_shape_has_three_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .hand(P0, &[WILD_SHAPE])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    for (mode, pt, kind, keyword) in [
        (0, (1, 3), "Turtle", Keyword::Hexproof),
        (1, (1, 5), "Spider", Keyword::Reach),
        (2, (3, 3), "Elephant", Keyword::Trample),
    ] {
        let s = build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = settle(&cast_mode(
            &s,
            P0,
            &WILD_SHAPE,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            Some(mode),
        ));
        assert_eq!(pt_of(&s, giant), (Some(pt.0), Some(pt.1)), "{kind}");
        let c = s.characteristics(giant).unwrap();
        assert!(c.has_subtype(kind));
        assert!(!c.has_subtype("Giant"));
        assert!(s.has_keyword(giant, keyword));
    }
}

/// You Happen On a Glade: two basic lands, or a permanent card back.
#[test]
fn you_happen_on_a_glade_has_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[YOU_HAPPEN_ON_A_GLADE])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &YOU_HAPPEN_ON_A_GLADE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = choose(&s, P0, vec![forest, island]);
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = Scenario::new()
        .hand(P0, &[YOU_HAPPEN_ON_A_GLADE])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let refused = try_cast_mode_refused(&s, bolt);
    assert!(refused, "a permanent card only");
    let s = settle(&cast_mode(
        &s,
        P0,
        &YOU_HAPPEN_ON_A_GLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(in_hand_named(&s, P0, "Grizzly Bears"));
}

fn try_cast_mode_refused(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::cast(P0, s.find_in_hand(P0, &YOU_HAPPEN_ON_A_GLADE).unwrap())
            .targets(vec![Target::Object(target)])
            .mode(Some(1))
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// You Meet in a Tavern: creatures from the top five, or +2/+2 for the team.
#[test]
fn you_meet_in_a_tavern_has_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[YOU_MEET_IN_A_TAVERN])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                SAVANNAH_LIONS,
                ISLAND,
                HILL_GIANT,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &YOU_MEET_IN_A_TAVERN,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = choose(&s, P0, vec![bears, lions]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 4);

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[YOU_MEET_IN_A_TAVERN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &YOU_MEET_IN_A_TAVERN,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(pt_of(&s, bears), (Some(4), Some(4)));
    assert_eq!(pt_of(&s, giant), (Some(3), Some(3)));
}

// ----- Gnoll Hunter ----------------------------------------------------------------------

/// Gnoll Hunter: pack tactics puts a +1/+1 counter on it when the attack's
/// total power is 6 or more.
#[test]
fn gnoll_hunter_grows_with_pack_tactics() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GNOLL_HUNTER, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let gnoll = s.find_on_battlefield(P0, &GNOLL_HUNTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[gnoll, giant, bears], P1));
    assert_eq!(
        s.object(gnoll)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Sylvan Shepherd -------------------------------------------------------------------

/// Sylvan Shepherd: attacking rolls a d20 and gains life by the table.
#[test]
fn sylvan_shepherd_rolls_for_life() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SYLVAN_SHEPHERD])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let shepherd = s.find_on_battlefield(P0, &SYLVAN_SHEPHERD).unwrap();
    let s = resolve_top(&attack(&s, P0, &[shepherd], P1));
    let natural = s
        .history
        .this_turn
        .iter()
        .find_map(|e| match e {
            GameEvent::DieRolled { natural, .. } => Some(*natural),
            _ => None,
        })
        .expect("a roll");
    let gained = match natural {
        1..=9 => 1,
        10..=19 => 2,
        _ => 5,
    };
    assert_eq!(s.player(P0).life, 20 + gained);
}

// ----- Ochre Jelly -----------------------------------------------------------------------

/// Ochre Jelly: dying with five counters makes a copy at the next end step
/// that enters with two (half, rounded down).
#[test]
fn ochre_jelly_splits_at_the_next_end_step() {
    let s = Scenario::new()
        .hand(P0, &[OCHRE_JELLY, MURDER])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &OCHRE_JELLY,
        vec![],
        5,
        Payment::from_pool(),
    ));
    let jelly = s.find_on_battlefield(P0, &OCHRE_JELLY).unwrap();
    assert_eq!(s.power(jelly), Some(5));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(jelly)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &OCHRE_JELLY).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let token = s.find_on_battlefield(P0, &OCHRE_JELLY).expect("the copy");
    assert_eq!(
        s.object(token)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// "Whenever this creature deals combat damage to a player, exile up to that
/// many target cards from their graveyard. Put a +1/+1 counter on this
/// creature for each creature card exiled this way. You gain 1 life for each
/// noncreature card exiled this way."
#[test]
fn froghemoth_exiles_up_to_the_damage_from_that_players_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FROGHEMOTH])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB, LIGHTNING_BOLT, SHOCK, FOREST, SWAMP])
        .build();
    let frog = s.find_on_battlefield(P0, &FROGHEMOTH).unwrap();
    let theirs = |c: &OracleId| Target::Object(s.find_in_graveyard(P1, c).unwrap());
    let mine = Target::Object(s.find_in_graveyard(P0, &BEAR_CUB).unwrap());
    let s = attack(&s, P0, &[frog], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    let five = vec![
        theirs(&BEAR_CUB),
        theirs(&LIGHTNING_BOLT),
        theirs(&SHOCK),
        theirs(&FOREST),
        theirs(&SWAMP),
    ];
    for targets in [five, vec![mine]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "four damage: at most four cards, and only from the damaged player's graveyard"
        );
    }
    let life = s.players[0].life;
    let s = answer_targets(
        &s,
        vec![theirs(&BEAR_CUB), theirs(&LIGHTNING_BOLT), theirs(&FOREST)],
    );
    assert_eq!(counters(&s, frog), 1, "one creature card exiled");
    assert_eq!(s.players[0].life, life + 2, "two noncreature cards exiled");
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
}

/// Druid Class: landfall gains 1 life; level 2 plays an additional land;
/// level 3 makes a land a hasty creature whose power and toughness are each
/// the number of lands you control.
#[test]
fn druid_class_gains_life_plays_two_lands_and_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUID_CLASS])
        .class_level(P0, &DRUID_CLASS, 2)
        .battlefield(P0, &[FOREST, ISLAND])
        .hand(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let class = s.find_on_battlefield(P0, &DRUID_CLASS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let life = s.players[0].life;
    let s = settle(&play_land(&s, P0, &FOREST));
    let s = settle(&play_land(&s, P0, &SWAMP));
    assert_eq!(s.players[0].life, life + 2, "two landfall triggers");
    // Abilities: 0 landfall, 1 the level 2 bar, 2 its static, 3 the level 3
    // bar, 4 the level 3 trigger.
    let s = resolve_top(&activate(&s, P0, class, 3, vec![], Payment::from_pool()).unwrap());
    let s = answer_targets(&s, vec![Target::Object(island)]);
    assert!(s.is_creature(island));
    assert!(s.has_keyword(island, Keyword::Haste));
    assert_eq!(pt_of(&s, island), (Some(4), Some(4)), "four lands");
}

// ===========================================================================================
// Cards with dice, pack tactics and dungeons (collector numbers 181-213)

/// A seed whose first d20 rolls are `naturals`, in order.
fn seed(naturals: &[u64]) -> u64 {
    (0..100_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed")
}

/// The game's dice will roll `naturals`.
fn rig(s: &GameState, naturals: &[u64]) -> GameState {
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed(naturals));
    s
}

/// Chooses Lost Mine of Phandelver if a dungeon is asked for.
fn lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

/// The name of the room P0's venture marker is in.
fn room(s: &GameState) -> Option<String> {
    queries::dungeon_view(s, P0).map(|v| v.rooms[v.room as usize].name.clone())
}

fn venture_card() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
        .spell(vec![], Effect::venture())
}

fn venture_once(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Venture").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

// ----- Ellywick Tumblestrum --------------------------------------------------------------

/// Ellywick: +1 ventures into the dungeon.
#[test]
fn ellywick_ventures_with_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLYWICK_TUMBLESTRUM])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let ellywick = s.find_on_battlefield(P0, &ELLYWICK_TUMBLESTRUM).unwrap();
    let i = ability_index(&s, ellywick, "Venture");
    let s = lost_mine(&resolve_top(
        &activate(&s, P0, ellywick, i, vec![], Payment::default()).unwrap(),
    ));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    assert_eq!(
        s.object(ellywick).unwrap().counter(&CounterKind::Loyalty),
        5
    );
}

/// Ellywick -2: look at six, may take a creature; a legendary one gains 3
/// life; the rest go to the bottom.
#[test]
fn ellywick_minus_two_digs_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLYWICK_TUMBLESTRUM])
        .library(
            P0,
            &[
                ISLAND,
                GRIZZLY_BEARS,
                VARIS_SILVERYMOON_RANGER,
                FOREST,
                FOREST,
                FOREST,
                HILL_GIANT,
                SWAMP,
            ],
        )
        .build();
    let ellywick = s.find_on_battlefield(P0, &ELLYWICK_TUMBLESTRUM).unwrap();
    let i = ability_index(&s, ellywick, "Look at the top six");
    let dig = resolve_top(&activate(&s, P0, ellywick, i, vec![], Payment::default()).unwrap());
    let bears = find_in_library(&dig, P0, &GRIZZLY_BEARS).unwrap();
    let varis = find_in_library(&dig, P0, &VARIS_SILVERYMOON_RANGER).unwrap();
    let seventh = find_in_library(&dig, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &dig,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![seventh]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top six are looked at"
    );
    let plain = choose(&dig, P0, vec![bears]);
    assert!(plain.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plain.player(P0).life, 20, "not legendary");
    assert_eq!(plain.player(P0).library.len(), 7);
    let legend = choose(&dig, P0, vec![varis]);
    assert!(legend.find_in_hand(P0, &VARIS_SILVERYMOON_RANGER).is_some());
    assert_eq!(legend.player(P0).life, 23, "legendary: gain 3");
    let none = choose(&dig, P0, vec![]);
    assert_eq!(none.player(P0).life, 20);
    assert_eq!(none.player(P0).hand.len(), 0);
    assert_eq!(none.player(P0).library.len(), 8);
}

/// Ellywick -7: the emblem gives creatures trample, haste and +2/+2 for each
/// differently named dungeon completed.
#[test]
fn ellywick_emblem_counts_completed_dungeons() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ELLYWICK_TUMBLESTRUM, GRIZZLY_BEARS])
        .build();
    let ellywick = s.find_on_battlefield(P0, &ELLYWICK_TUMBLESTRUM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    s.object_mut(ellywick)
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 7);
    let i = ability_index(&s, ellywick, "emblem");
    let s = resolve_top(&activate(&s, P0, ellywick, i, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.power(bears), Some(2), "no dungeon completed");
    let mut done = s.clone();
    done.player_mut(P0)
        .completed_dungeons
        .push(mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER);
    assert_eq!(done.power(bears), Some(4));
    // The same dungeon completed again counts once.
    done.player_mut(P0)
        .completed_dungeons
        .push(mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER);
    assert_eq!(done.power(bears), Some(4));
    done.player_mut(P0)
        .completed_dungeons
        .push(mtg_engine::mechanics::dungeon::TOMB_OF_ANNIHILATION);
    assert_eq!(done.toughness(bears), Some(6), "two differently named");
    let theirs = Scenario::new().battlefield(P1, &[GRIZZLY_BEARS]).build();
    assert_eq!(
        theirs.power(theirs.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
}

// ----- Find the Path ---------------------------------------------------------------------

/// Find the Path: ventures as it enters; the enchanted land taps for {G}{G}.
#[test]
fn find_the_path_ventures_and_taps_for_two_green() {
    let s = Scenario::new()
        .hand(P0, &[FIND_THE_PATH])
        .battlefield(P0, &[ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIND_THE_PATH,
        vec![Target::Object(island)],
        Payment::from_pool(),
    ));
    let s = lost_mine(&resolve_top(&s));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    let s = keep_all(&resolve_top(&s));
    let before = s.player(P0).mana_pool.get(ManaType::Green);
    let s = activate(&s, P0, island, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), before + 2);
    // A non-land can't be enchanted.
    let s = Scenario::new()
        .hand(P0, &[FIND_THE_PATH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FIND_THE_PATH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Intrepid Outlander ----------------------------------------------------------------

/// Intrepid Outlander: pack tactics ventures only with 6 total power.
#[test]
fn intrepid_outlander_ventures_with_pack_tactics() {
    let build = |other: OracleId| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[INTREPID_OUTLANDER, other.clone()])
            .library(P0, &[ISLAND, ISLAND])
            .build()
    };
    let s = build(HILL_GIANT);
    let outlander = s.find_on_battlefield(P0, &INTREPID_OUTLANDER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    // 2 + 3 power: no.
    let weak = attack(&s, P0, &[outlander, giant], P1);
    assert!(weak.stack.is_empty() && weak.pending.is_none());
    // 2 + 3 + 2 = 7.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INTREPID_OUTLANDER, HILL_GIANT, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let ids: Vec<ObjectId> = [INTREPID_OUTLANDER, HILL_GIANT, GRIZZLY_BEARS]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = lost_mine(&resolve_top(&attack(&s, P0, &ids, P1)));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
}

// ----- Loathsome Troll -------------------------------------------------------------------

/// Loathsome Troll: from the graveyard, {3}{G} rolls: 1-9 to the top of the
/// library, 10-19 to hand, 20 to the battlefield tapped.
#[test]
fn loathsome_troll_returns_by_the_roll() {
    let s = Scenario::new()
        .graveyard(P0, &[LOATHSOME_TROLL])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let troll = s.find_in_graveyard(P0, &LOATHSOME_TROLL).unwrap();
    let i = ability_index(&s, troll, "Roll a d20");
    let activated = activate(&s, P0, troll, i, vec![], Payment::from_pool()).unwrap();
    let low = resolve_top(&rig(&activated, &[9]));
    assert_eq!(low.player(P0).library.len(), 3);
    let top = low.player(P0).library[0];
    assert_eq!(low.object(top).unwrap().card.name, "Loathsome Troll");
    let mid = resolve_top(&rig(&activated, &[10]));
    assert!(mid.find_in_hand(P0, &LOATHSOME_TROLL).is_some());
    let high = resolve_top(&rig(&activated, &[20]));
    let on = high
        .find_on_battlefield(P0, &LOATHSOME_TROLL)
        .expect("returned");
    assert!(high.object(on).unwrap().tapped);
    // On the battlefield the ability can't be activated.
    let alive = Scenario::new()
        .battlefield(P0, &[LOATHSOME_TROLL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let troll = alive.find_on_battlefield(P0, &LOATHSOME_TROLL).unwrap();
    assert!(activate(&alive, P0, troll, 0, vec![], Payment::from_pool()).is_err());
}

// ----- Varis, Silverymoon Ranger ---------------------------------------------------------

/// Varis: casting a creature or planeswalker spell ventures, once each turn;
/// other spells don't.
#[test]
fn varis_ventures_on_creature_and_planeswalker_spells_once_a_turn() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-pw"), "Test Walker", "{0}", "Test", 3);
    let s = Scenario::new()
        .battlefield(P0, &[VARIS_SILVERYMOON_RANGER])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .card_in_hand(P0, walker)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 8)
        .mana(P0, ManaType::Red, 1)
        .build();
    // A noncreature, nonplaneswalker spell: nothing.
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(shock.stack.len() == 1, "just the spell");
    let s = resolve_top(&shock);
    // A planeswalker spell ventures.
    let card = s.find_in_hand_named(P0, "Test Walker").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = lost_mine(&resolve_top(&s));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    let s = resolve_top(&keep_all(&resolve_top(&s)));
    assert!(s.stack.is_empty());
    // A creature spell the same turn: no second venture.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "only the spell: once each turn");
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    // A creature spell on a fresh turn ventures again.
    let fresh = Scenario::new()
        .battlefield(P0, &[VARIS_SILVERYMOON_RANGER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let fresh = cast(&fresh, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(fresh.stack.len(), 2, "the spell and the trigger");
}

/// Varis: completing a dungeon makes a 2/2 Wolf.
#[test]
fn varis_makes_a_wolf_when_a_dungeon_is_completed() {
    let mut scenario = Scenario::new()
        .battlefield(P0, &[VARIS_SILVERYMOON_RANGER])
        .library(P0, &[ISLAND, ISLAND, ISLAND]);
    for _ in 0..4 {
        scenario = scenario.card_in_hand(P0, venture_card());
    }
    let s = scenario.build();
    // Cave Entrance, Goblin Lair, Dark Pool, Temple of Dumathoin.
    let s = keep_all(&resolve_top(&lost_mine(&venture_once(&s))));
    let s = resolve_top(&option(&venture_once(&s), P0, 0));
    let s = resolve_top(&option(&venture_once(&s), P0, 1));
    assert_eq!(wolves(&s), 0);
    let s = venture_once(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(wolves(&s), 1, "the Wolf token");
}

fn wolves(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Wolf Token")
        .count()
}

// ----- Wandering Troubadour --------------------------------------------------------------

/// Wandering Troubadour: ventures at your end step if a land entered under
/// your control this turn.
#[test]
fn wandering_troubadour_ventures_after_a_land_drop() {
    let build = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[WANDERING_TROUBADOUR])
            .hand(P0, &[FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .unknown_library(P1, 5)
            .build()
    };
    let s = play_land(&build(), P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = lost_mine(&resolve_top(&s));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    // No land: nothing triggers.
    let s = advance_until(&build(), |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(room(&s), None);
}

// ----- Werewolf Pack Leader --------------------------------------------------------------

/// Werewolf Pack Leader: pack tactics draws only with 6 total power.
#[test]
fn werewolf_pack_leader_draws_with_pack_tactics() {
    let build = |other: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WEREWOLF_PACK_LEADER, other.clone()])
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let a = s.find_on_battlefield(P0, &WEREWOLF_PACK_LEADER).unwrap();
        let b = s.find_on_battlefield(P0, &other).unwrap();
        settle_g(&attack(&s, P0, &[a, b], P1))
    };
    assert_eq!(build(HILL_GIANT).player(P0).hand.len(), 1, "3 + 3 power");
    assert_eq!(build(GRIZZLY_BEARS).player(P0).hand.len(), 0, "3 + 2 power");
}

fn settle_g(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// {3}{G}: base 5/3, trample, and is a Werewolf until end of turn (current
/// Oracle text: it stays a Human).
#[test]
fn werewolf_pack_leader_becomes_a_five_three_werewolf() {
    let s = Scenario::new()
        .battlefield(P0, &[WEREWOLF_PACK_LEADER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let wolf = s.find_on_battlefield(P0, &WEREWOLF_PACK_LEADER).unwrap();
    assert!(s.characteristics(wolf).unwrap().has_subtype("Human"));
    let i = ability_index(&s, wolf, "base power and toughness 5/3");
    let s = resolve_top(&activate(&s, P0, wolf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(5), Some(3)));
    assert!(s.has_keyword(wolf, Keyword::Trample));
    let c = s.characteristics(wolf).unwrap();
    assert!(c.has_subtype("Human"), "still a Human");
    assert!(c.has_subtype("Werewolf"));
    // It wears off at end of turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(wolf), Some(3));
}

// ----- You Find a Cursed Idol ------------------------------------------------------------

/// You Find a Cursed Idol: destroy an artifact, destroy an enchantment, or
/// a Treasure and a venture; each destroy mode needs its own kind of target.
#[test]
fn you_find_a_cursed_idol_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[YOU_FIND_A_CURSED_IDOL])
            .battlefield(P1, &[SOL_RING, PACIFISM, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let go = |s: &GameState, mode: usize, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &YOU_FIND_A_CURSED_IDOL).unwrap();
        try_cast_mode(s, card, mode, targets)
    };
    // Smash It: an artifact, not an enchantment or creature.
    assert!(go(&s, 0, vec![Target::Object(pacifism)]).is_err());
    assert!(go(&s, 0, vec![Target::Object(bears)]).is_err());
    let smashed = resolve_top(&go(&s, 0, vec![Target::Object(ring)]).unwrap());
    assert!(smashed.find_on_battlefield(P1, &SOL_RING).is_none());
    // Lift the Curse: an enchantment.
    assert!(go(&s, 1, vec![Target::Object(ring)]).is_err());
    let lifted = resolve_top(&go(&s, 1, vec![Target::Object(pacifism)]).unwrap());
    assert!(lifted.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(lifted.find_on_battlefield(P1, &SOL_RING).is_some());
    // Steal Its Eyes: a Treasure, and a venture.
    let eyes = lost_mine(&resolve_top(&go(&s, 2, vec![]).unwrap()));
    assert!(
        eyes.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Treasure Token")
    );
    assert_eq!(room(&eyes).as_deref(), Some("Cave Entrance"));
}

fn try_cast_mode(
    s: &GameState,
    card: ObjectId,
    mode: usize,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}
