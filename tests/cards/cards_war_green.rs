//! War of the Spark (WAR): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Resolves everything on the stack (stopping at a decision).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates the planeswalker ability whose text contains `fragment` and resolves it.
fn walker(s: &GameState, walker: ObjectId, fragment: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, walker, fragment);
    settle(&activate(s, P0, walker, i, targets, Payment::from_pool()).unwrap())
}

/// Activates `id`'s mana ability for `color` (whichever ability index works).
fn tap_for(s: &GameState, id: ObjectId, color: ManaType) -> Option<GameState> {
    (0..8).find_map(|i| activate_for_mana(s, P0, id, i, Payment::default(), color).ok())
}

/// Whether P1 may declare these blocks.
fn can_block(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> bool {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// P0 attacks P1 with `attackers` and runs to the declare blockers decision.
fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Arboreal Grazer -------------------------------------------------------------------

/// Arboreal Grazer: put a land card from your hand onto the battlefield tapped, or not.
#[test]
fn arboreal_grazer_puts_a_land_onto_the_battlefield_tapped() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ARBOREAL_GRAZER, FOREST, LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARBOREAL_GRAZER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Only a land card can be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);

    let s = resolve_top(&cast(
        &build(),
        P0,
        &ARBOREAL_GRAZER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

// ----- Arlinn, Voice of the Pack ---------------------------------------------------------

/// Arlinn: Wolves enter with an additional +1/+1 counter, other creatures don't.
#[test]
fn arlinn_voice_of_the_pack_adds_a_counter_to_wolves() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[ARLINN_VOICE_OF_THE_PACK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let arlinn = s
        .find_on_battlefield(P0, &ARLINN_VOICE_OF_THE_PACK)
        .unwrap();
    let s = walker(&s, arlinn, "−2:", vec![]);
    assert_eq!(loyalty(&s, arlinn), 5);
    let wolves = named(&s, P0, "Wolf Token");
    assert_eq!(wolves.len(), 1);
    assert_eq!(counters(&s, wolves[0]), 1);
    assert_eq!(
        (s.power(wolves[0]), s.toughness(wolves[0])),
        (Some(3), Some(3))
    );
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(counters(&s, bear), 0);
}

// ----- Arlinn's Wolf ---------------------------------------------------------------------

/// Arlinn's Wolf: creatures with power 2 or less can't block it; larger ones can.
#[test]
fn arlinns_wolf_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ARLINNS_WOLF])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let wolf = s.find_on_battlefield(P0, &ARLINNS_WOLF).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_blockers(&s, &[wolf]);
    assert!(!can_block(&s, &[(bear, wolf)]));
    assert!(can_block(&s, &[(angel, wolf)]));
}

// ----- Awakening of Vitu-Ghazi -----------------------------------------------------------

/// Awakening of Vitu-Ghazi: nine counters on your land, which becomes a legendary 0/0 Elemental
/// creature with haste named Vitu-Ghazi, still a land.
#[test]
fn awakening_of_vitu_ghazi_animates_a_land() {
    let s = Scenario::new()
        .hand(P0, &[AWAKENING_OF_VITU_GHAZI])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AWAKENING_OF_VITU_GHAZI,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &AWAKENING_OF_VITU_GHAZI,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, forest), 9);
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(9), Some(9)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let o = s.object(forest).unwrap();
    assert_eq!(s.characteristics(forest).unwrap().name, "Vitu-Ghazi");
    assert!(
        s.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    let _ = o;
}

// ----- Band Together ---------------------------------------------------------------------

/// Band Together: both creatures deal damage equal to their power to another target creature.
#[test]
fn band_together_has_two_creatures_deal_damage() {
    let s = Scenario::new()
        .hand(P0, &[BAND_TOGETHER])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[ENFORCER_GRIFFIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let griffin = s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).unwrap();
    // The recipient is "another" creature.
    assert!(
        try_cast(
            &s,
            P0,
            &BAND_TOGETHER,
            vec![
                Target::Object(bear),
                Target::Object(angel),
                Target::Object(bear)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &BAND_TOGETHER,
        vec![
            Target::Object(bear),
            Target::Object(angel),
            Target::Object(griffin),
        ],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).is_none());
    // Neither of the sources was dealt damage.
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

/// Band Together with a single creature: 2 damage isn't enough for a 3/4.
#[test]
fn band_together_works_with_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[BAND_TOGETHER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ENFORCER_GRIFFIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let griffin = s.find_on_battlefield(P1, &ENFORCER_GRIFFIN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BAND_TOGETHER,
        vec![
            Target::Object(bear),
            Target::Unchosen,
            Target::Object(griffin),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(griffin).unwrap().damage, 2);
}

// ----- Bloom Hulk ------------------------------------------------------------------------

/// Bloom Hulk: a 4/4 that proliferates when it enters.
#[test]
fn bloom_hulk_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[BLOOM_HULK])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLOOM_HULK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
    let hulk = s.find_on_battlefield(P0, &BLOOM_HULK).unwrap();
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(4), Some(4)));
}

// ----- Bond of Flourishing ---------------------------------------------------------------

/// Bond of Flourishing: a permanent card from the top three to your hand; gain 3 life.
#[test]
fn bond_of_flourishing_takes_a_permanent_card() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BOND_OF_FLOURISHING])
            .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, SHOCK, FOREST])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let bolt = s.player(P0).library[0];
    let bear = s.player(P0).library[1];
    let s = cast(&s, P0, &BOND_OF_FLOURISHING, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // A nonpermanent card can't be taken.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    let s = if s.pending.is_some() {
        // The rest go on the bottom in any order.
        let rest = s.player(P0).library.iter().copied().take(2).collect();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 23);
}

/// Bond of Flourishing: declining still gains 3 life.
#[test]
fn bond_of_flourishing_may_take_nothing() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_FLOURISHING])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOND_OF_FLOURISHING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let s = if s.pending.is_some() {
        let rest = s.player(P0).library.iter().copied().take(3).collect();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).life, 23);
}

// ----- Centaur Nurturer ------------------------------------------------------------------

/// Centaur Nurturer: gain 3 life when it enters; taps for one mana of any color.
#[test]
fn centaur_nurturer_gains_life_and_taps_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[CENTAUR_NURTURER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CENTAUR_NURTURER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new().battlefield(P0, &[CENTAUR_NURTURER]).build();
    let nurturer = s.find_on_battlefield(P0, &CENTAUR_NURTURER).unwrap();
    let t = tap_for(&s, nurturer, ManaType::Blue).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Challenger Troll ------------------------------------------------------------------

/// Challenger Troll: creatures with power 4 or greater can't be blocked by more than one
/// creature; smaller ones still can.
#[test]
fn challenger_troll_limits_blockers_of_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CHALLENGER_TROLL, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let troll = s.find_on_battlefield(P0, &CHALLENGER_TROLL).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blockers = named(&s, P1, "Bear Cub");
    let big = to_blockers(&s, &[troll]);
    assert!(can_block(&big, &[(blockers[0], troll)]));
    assert!(!can_block(
        &big,
        &[(blockers[0], troll), (blockers[1], troll)]
    ));
    let small = to_blockers(&s, &[grizzly]);
    assert!(can_block(
        &small,
        &[(blockers[0], grizzly), (blockers[1], grizzly)]
    ));
}

// ----- Courage in Crisis -----------------------------------------------------------------

/// Courage in Crisis: a counter on a creature, then proliferate.
#[test]
fn courage_in_crisis_counters_then_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[COURAGE_IN_CRISIS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COURAGE_IN_CRISIS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Evolution Sage --------------------------------------------------------------------

/// Evolution Sage: proliferate whenever a land enters under your control.
#[test]
fn evolution_sage_proliferates_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[EVOLUTION_SAGE, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Finale of Devastation -------------------------------------------------------------

/// Finale of Devastation: search the library (or graveyard) for a creature with mana value X or
/// less and put it onto the battlefield.
#[test]
fn finale_of_devastation_fetches_a_creature_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_DEVASTATION])
        .library(P0, &[FOREST, SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FINALE_OF_DEVASTATION,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The library only.
    let s = option(&s, P0, 0);
    // Mana value 5 is too much for X = 2.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // X below 10: no pump.
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
}

/// Finale of Devastation can take the creature from the graveyard instead.
#[test]
fn finale_of_devastation_fetches_a_creature_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_DEVASTATION])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FINALE_OF_DEVASTATION,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Finale of Devastation with X 10 or more: creatures get +X/+X and haste.
#[test]
fn finale_of_devastation_with_ten_pumps_the_team() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_DEVASTATION])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 12)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FINALE_OF_DEVASTATION,
        vec![],
        10,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.power(bear), Some(12));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

// ----- Forced Landing --------------------------------------------------------------------

/// Forced Landing: a flying creature goes to the bottom of its owner's library; a nonflier is
/// no target.
#[test]
fn forced_landing_bottoms_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[FORCED_LANDING])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FORCED_LANDING,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &FORCED_LANDING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(
        s.object(*library.last().unwrap()).unwrap().card.name,
        "Serra Angel"
    );
}

// ----- God-Eternal Rhonas ----------------------------------------------------------------

/// God-Eternal Rhonas: doubles the power of your other creatures and gives them vigilance.
#[test]
fn god_eternal_rhonas_doubles_power_and_gives_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[GOD_ETERNAL_RHONAS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GOD_ETERNAL_RHONAS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(4));
    assert_eq!(s.toughness(mine), Some(2));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(s.power(theirs), Some(2));
    let rhonas = s.find_on_battlefield(P0, &GOD_ETERNAL_RHONAS).unwrap();
    assert_eq!(s.power(rhonas), Some(5));
    assert!(s.has_keyword(rhonas, Keyword::Deathtouch));
}

/// God-Eternal Rhonas dying: third from the top of its owner's library.
#[test]
fn god_eternal_rhonas_returns_to_the_library_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P0, &[GOD_ETERNAL_RHONAS])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Black, 2)
        .build();
    let rhonas = s.find_on_battlefield(P0, &GOD_ETERNAL_RHONAS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(rhonas)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(library[2]).unwrap().card.name,
        "God-Eternal Rhonas"
    );
}

// ----- Jiang Yanggu, Wildcrafter ---------------------------------------------------------

/// Jiang Yanggu: creatures with a +1/+1 counter tap for mana of any color; others don't.
#[test]
fn jiang_yanggu_gives_countered_creatures_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[JIANG_YANGGU_WILDCRAFTER, BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let countered = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = tap_for(&s, countered, ManaType::Red).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(tap_for(&s, plain, ManaType::Red).is_none());
}

/// Jiang Yanggu −1: a +1/+1 counter on target creature.
#[test]
fn jiang_yanggu_minus_one_adds_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[JIANG_YANGGU_WILDCRAFTER, BEAR_CUB])
        .build();
    let jiang = s
        .find_on_battlefield(P0, &JIANG_YANGGU_WILDCRAFTER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = walker(&s, jiang, "−1:", vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(loyalty(&s, jiang), 2);
}

// ----- Kraul Stinger ---------------------------------------------------------------------

/// Kraul Stinger: a 2/2 deathtouch.
#[test]
fn kraul_stinger_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[KRAUL_STINGER]).build();
    let stinger = s.find_on_battlefield(P0, &KRAUL_STINGER).unwrap();
    assert!(s.has_keyword(stinger, Keyword::Deathtouch));
    assert_eq!((s.power(stinger), s.toughness(stinger)), (Some(2), Some(2)));
}

// ----- Kronch Wrangler -------------------------------------------------------------------

/// Kronch Wrangler: a counter when a creature with power 4 or greater enters under your control.
#[test]
fn kronch_wrangler_grows_when_a_big_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P0, &[KRONCH_WRANGLER])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let wrangler = s.find_on_battlefield(P0, &KRONCH_WRANGLER).unwrap();
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, wrangler), 0);
    let s = settle(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, wrangler), 1);
}

// ----- Mowu, Loyal Companion -------------------------------------------------------------

/// Mowu: +1/+1 counters put on it get one extra; other creatures aren't affected.
#[test]
fn mowu_gets_an_extra_counter() {
    let s = Scenario::new()
        .hand(P0, &[COURAGE_IN_CRISIS, COURAGE_IN_CRISIS])
        .battlefield(P0, &[MOWU_LOYAL_COMPANION, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let mowu = s.find_on_battlefield(P0, &MOWU_LOYAL_COMPANION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast_on = |s: &GameState, target: ObjectId| {
        let s = resolve_top(&cast(
            s,
            P0,
            &COURAGE_IN_CRISIS,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        // Proliferate: choose nothing.
        choose_targets(&s, P0, vec![])
    };
    let s = cast_on(&s, bear);
    assert_eq!(counters(&s, bear), 1);
    let s = cast_on(&s, mowu);
    assert_eq!(counters(&s, mowu), 2);
}

// ----- Nissa, Who Shakes the World -------------------------------------------------------

/// Nissa: tapping a Forest for mana adds an additional {G}; other lands don't.
#[test]
fn nissa_doubles_forest_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WHO_SHAKES_THE_WORLD, FOREST, MOUNTAIN])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let t = act(
        &s,
        GameAction::activate(P0, forest, 0)
            .payment(Payment::default())
            .build(),
    );
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Green), 2);
    let t = act(
        &s,
        GameAction::activate(P0, mountain, 0)
            .payment(Payment::default())
            .build(),
    );
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Nissa +1: three counters on a noncreature land, untap it, it becomes a 0/0 Elemental creature
/// with vigilance and haste that's still a land.
#[test]
fn nissa_plus_one_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WHO_SHAKES_THE_WORLD])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let nissa = s
        .find_on_battlefield(P0, &NISSA_WHO_SHAKES_THE_WORLD)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = walker(&s, nissa, "+1:", vec![Target::Object(forest)]);
    assert_eq!(counters(&s, forest), 3);
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.is_creature(forest));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Vigilance));
    assert!(s.has_keyword(forest, Keyword::Haste));
    // Now a creature: not a legal target again.
    let i = ability_index(&s, nissa, "+1:");
    let t = Scenario::new()
        .battlefield(P0, &[NISSA_WHO_SHAKES_THE_WORLD, GRIZZLY_BEARS])
        .build();
    let nissa = t
        .find_on_battlefield(P0, &NISSA_WHO_SHAKES_THE_WORLD)
        .unwrap();
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &t,
            P0,
            nissa,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Nissa −8: an emblem making your lands indestructible, and all Forests from your library enter
/// tapped.
#[test]
fn nissa_minus_eight_fetches_every_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WHO_SHAKES_THE_WORLD, MOUNTAIN])
        .counters(P0, &NISSA_WHO_SHAKES_THE_WORLD, CounterKind::Loyalty, 3)
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .build();
    let nissa = s
        .find_on_battlefield(P0, &NISSA_WHO_SHAKES_THE_WORLD)
        .unwrap();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = walker(&s, nissa, "−8:", vec![]);
    let s = if s.pending.is_some() {
        choose(&s, P0, forests)
    } else {
        s
    };
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(lands.len(), 2);
    for land in lands {
        assert!(s.object(land).unwrap().tapped);
        assert!(s.has_keyword(land, Keyword::Indestructible));
    }
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.has_keyword(mountain, Keyword::Indestructible));
    assert!(find_in_library(&s, P0, &MOUNTAIN).is_some());
}

// ----- Nissa's Triumph -------------------------------------------------------------------

/// Nissa's Triumph: up to two basic Forests; with a Nissa, up to three lands.
#[test]
fn nissas_triumph_searches_forests_or_lands() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_TRIUMPH])
        .library(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = resolve_top(&cast(&s, P0, &NISSAS_TRIUMPH, vec![], Payment::from_pool()));
    // Not a Forest, and not three.
    let try_choose = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(vec![mountain]).is_err());
    assert!(try_choose(forests.clone()).is_err());
    let s = choose(&s, P0, forests[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = Scenario::new()
        .hand(P0, &[NISSAS_TRIUMPH])
        .battlefield(P0, &[NISSA_WHO_SHAKES_THE_WORLD])
        .library(P0, &[FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let lands: Vec<ObjectId> = s.player(P0).library.iter().copied().take(3).collect();
    let s = resolve_top(&cast(&s, P0, &NISSAS_TRIUMPH, vec![], Payment::from_pool()));
    let s = choose(&s, P0, lands);
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Paradise Druid --------------------------------------------------------------------

/// Paradise Druid: hexproof only while untapped; taps for any color.
#[test]
fn paradise_druid_has_hexproof_while_untapped() {
    let s = Scenario::new().battlefield(P0, &[PARADISE_DRUID]).build();
    let druid = s.find_on_battlefield(P0, &PARADISE_DRUID).unwrap();
    assert!(s.has_keyword(druid, Keyword::Hexproof));
    let t = tap_for(&s, druid, ManaType::White).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::White), 1);
    assert!(!t.has_keyword(druid, Keyword::Hexproof));
}

// ----- Planewide Celebration -------------------------------------------------------------

/// Planewide Celebration: choose four modes, the same one more than once if you like.
#[test]
fn planewide_celebration_chooses_four_modes() {
    let s = Scenario::new()
        .hand(P0, &[PLANEWIDE_CELEBRATION])
        .graveyard(P0, &[BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s.find_in_hand(P0, &PLANEWIDE_CELEBRATION).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Two Citizens, a return, and a gain: modes in printed order.
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 0, 1, 3])
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Citizen Token").len(), 2);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 24);
    let citizen = named(&s, P0, "Citizen Token")[0];
    assert_eq!(s.characteristics(citizen).unwrap().colors.len(), 5);
    let _ = grizzly;
}

/// Planewide Celebration: proliferate as one of the modes.
#[test]
fn planewide_celebration_can_proliferate() {
    let s = Scenario::new()
        .hand(P0, &[PLANEWIDE_CELEBRATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 7)
        .build();
    let card = s.find_in_hand(P0, &PLANEWIDE_CELEBRATION).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![2, 3, 3, 3])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(grizzly)]);
    assert_eq!(counters(&s, grizzly), 2);
    assert_eq!(s.player(P0).life, 32);
}

// ----- Pollenbright Druid ----------------------------------------------------------------

/// Pollenbright Druid: choose a counter on a creature, or proliferate.
#[test]
fn pollenbright_druid_chooses_a_mode() {
    let build = || {
        Scenario::new()
            .hand(P0, &[POLLENBRIGHT_DRUID])
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POLLENBRIGHT_DRUID,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(counters(&s, bear), 2);

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POLLENBRIGHT_DRUID,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = settle(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(counters(&s, bear), 2);
}

// ----- Primordial Wurm -------------------------------------------------------------------

/// Primordial Wurm: a vanilla 7/6.
#[test]
fn primordial_wurm_is_a_vanilla_seven_six() {
    let s = Scenario::new().battlefield(P0, &[PRIMORDIAL_WURM]).build();
    let wurm = s.find_on_battlefield(P0, &PRIMORDIAL_WURM).unwrap();
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(7), Some(6)));
}

// ----- Steady Aim ------------------------------------------------------------------------

/// Steady Aim: untap a creature; it gets +1/+4 and reach.
#[test]
fn steady_aim_untaps_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[STEADY_AIM])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &STEADY_AIM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(6)));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

// ----- Storm the Citadel -----------------------------------------------------------------

/// Storm the Citadel: creatures get +2/+2, and a creature that damages a player destroys one of
/// their artifacts or enchantments.
#[test]
fn storm_the_citadel_pumps_and_destroys_on_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[STORM_THE_CITADEL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &STORM_THE_CITADEL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P1).life, 16);
}

// ----- Thundering Ceratok ----------------------------------------------------------------

/// Thundering Ceratok: other creatures you control gain trample until end of turn.
#[test]
fn thundering_ceratok_gives_the_others_trample() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERING_CERATOK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THUNDERING_CERATOK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    let ceratok = s.find_on_battlefield(P0, &THUNDERING_CERATOK).unwrap();
    assert!(s.has_keyword(ceratok, Keyword::Trample));
}

// ----- Vivien, Champion of the Wilds -----------------------------------------------------

/// Vivien: creature spells can be cast as though they had flash (in response to a spell).
#[test]
fn vivien_champion_gives_creature_spells_flash() {
    let build = |walker: bool| {
        let mut s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2);
        if walker {
            s = s.battlefield(P0, &[VIVIEN_CHAMPION_OF_THE_WILDS]);
        }
        let s = s.build();
        cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = build(true);
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
    let s = build(false);
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Vivien +1: a creature gains reach and vigilance until your next turn.
#[test]
fn vivien_champion_plus_one_grants_reach_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_CHAMPION_OF_THE_WILDS, BEAR_CUB])
        .build();
    let vivien = s
        .find_on_battlefield(P0, &VIVIEN_CHAMPION_OF_THE_WILDS)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = walker(&s, vivien, "+1:", vec![Target::Object(bear)]);
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(loyalty(&s, vivien), 5);
}

/// Vivien −2: exile one of the top three face down; you may cast it if it's a creature.
#[test]
fn vivien_champion_minus_two_lets_you_cast_an_exiled_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[VIVIEN_CHAMPION_OF_THE_WILDS])
            .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST, FOREST])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    for (which, castable) in [(0usize, true), (1, false)] {
        let s = build();
        let vivien = s
            .find_on_battlefield(P0, &VIVIEN_CHAMPION_OF_THE_WILDS)
            .unwrap();
        let library = s.player(P0).library.clone();
        let chosen = library[which];
        let rest: Vec<ObjectId> = library[..3]
            .iter()
            .copied()
            .filter(|id| *id != chosen)
            .collect();
        let i = ability_index(&s, vivien, "−2:");
        let s = resolve_top(&activate(&s, P0, vivien, i, vec![], Payment::from_pool()).unwrap());
        let s = choose(&s, P0, vec![chosen]);
        let s = if s.pending.is_some() {
            choose(&s, P0, rest)
        } else {
            s
        };
        // The chosen card is then exiled face down (the only candidate).
        let s = choose(&s, P0, vec![chosen]);
        let name = if castable { BEAR_CUB } else { LIGHTNING_BOLT };
        let exiled = exiled(&s, &name);
        let targets = if castable {
            vec![]
        } else {
            vec![Target::Player(P1)]
        };
        assert_eq!(
            cast_from(&s, P0, exiled, targets, Payment::from_pool()).is_ok(),
            castable,
            "card {which}"
        );
    }
}

// ----- Vivien's Arkbow -------------------------------------------------------------------

/// Vivien's Arkbow: look at the top X, put a creature with mana value X or less onto the
/// battlefield.
#[test]
fn viviens_arkbow_puts_a_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIENS_ARKBOW])
        .hand(P0, &[FOREST])
        .library(P0, &[SERRA_ANGEL, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let arkbow = s.find_on_battlefield(P0, &VIVIENS_ARKBOW).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bear = s.player(P0).library[1];
    let i = ability_index(&s, arkbow, "Look at the top");
    let s = activate_x(
        &s,
        P0,
        arkbow,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
        2,
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Vivien's Grizzly ------------------------------------------------------------------

/// Vivien's Grizzly: a creature on top may be taken; anything else goes to the bottom.
#[test]
fn viviens_grizzly_takes_a_creature_or_planeswalker() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[VIVIENS_GRIZZLY])
            .library(P0, &[top, FOREST, FOREST])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build(BEAR_CUB);
    let grizzly = s.find_on_battlefield(P0, &VIVIENS_GRIZZLY).unwrap();
    let bear = s.player(P0).library[0];
    let i = ability_index(&s, grizzly, "Look at the top card");
    let s = resolve_top(&activate(&s, P0, grizzly, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());

    // Declining puts it on the bottom.
    let s = build(BEAR_CUB);
    let s = resolve_top(&activate(&s, P0, grizzly, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(*library.last().unwrap()).unwrap().card.name,
        "Bear Cub"
    );

    // A land on top goes to the bottom, with nothing to choose.
    let s = build(MOUNTAIN);
    let s = settle(&activate(&s, P0, grizzly, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(*library.last().unwrap()).unwrap().card.name,
        "Mountain"
    );
}

// ----- Wardscale Crocodile ---------------------------------------------------------------

/// Wardscale Crocodile: hexproof keeps the opponent's spells off it.
#[test]
fn wardscale_crocodile_has_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[WARDSCALE_CROCODILE])
        .mana(P1, ManaType::Red, 1)
        .build();
    let croc = s.find_on_battlefield(P0, &WARDSCALE_CROCODILE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(croc)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert_eq!((s.power(croc), s.toughness(croc)), (Some(5), Some(3)));
}
