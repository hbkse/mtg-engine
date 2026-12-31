//! Behaviour tests for the white Theros (THS) cards, and artifacts and
//! lands of the Theros block.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt with `targets`.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

// ----- Battlewise Valor -----

#[test]
fn battlewise_valor_pumps_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(b)]));
    assert_eq!(s.power(b), Some(4));
    assert_eq!(s.toughness(b), Some(4));
}

// ----- Dauntless Onslaught -----

#[test]
fn dauntless_onslaught_pumps_up_to_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[DAUNTLESS_ONSLAUGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let ids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let s = settle(&cast_pool(
        &s,
        &DAUNTLESS_ONSLAUGHT,
        vec![obj(ids[0]), obj(ids[1])],
    ));
    assert_eq!(s.power(ids[0]), Some(4));
    assert_eq!(s.power(ids[1]), Some(4));
}

#[test]
fn dauntless_onslaught_with_one_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DAUNTLESS_ONSLAUGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &DAUNTLESS_ONSLAUGHT, vec![obj(b)]));
    assert_eq!(s.power(b), Some(4));
}

// ----- Chosen by Heliod -----

#[test]
fn chosen_by_heliod_draws_and_gives_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CHOSEN_BY_HELIOD])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let hand = s.player(P0).hand.len();
    let s = settle(&cast_pool(&s, &CHOSEN_BY_HELIOD, vec![obj(b)]));
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    assert_eq!(s.toughness(b), Some(4));
    assert_eq!(s.power(b), Some(2));
}

// ----- Chained to the Rocks -----

#[test]
fn chained_to_the_rocks_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHAINED_TO_THE_ROCKS, DISENCHANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let m = bf(&s, P0, &MOUNTAIN);
    let s = cast_pool(&s, &CHAINED_TO_THE_ROCKS, vec![obj(m)]);
    let s = resolve_top(&s);
    let b = bf(&s, P1, &BEAR_CUB);
    let s = targets(&s, vec![obj(b)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // The Mountain leaves: the Aura goes and the creature returns.
    let aura = bf(&s, P0, &CHAINED_TO_THE_ROCKS);
    let d = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let s = settle(&cast_from(&s, P0, d, vec![obj(aura)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn chained_to_the_rocks_needs_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[CHAINED_TO_THE_ROCKS])
        .mana(P0, ManaType::White, 1)
        .build();
    let f = bf(&s, P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &CHAINED_TO_THE_ROCKS,
            vec![obj(f)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Ephara's Warden -----

#[test]
fn epharas_warden_taps_small_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[EPHARAS_WARDEN])
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .build();
    let w = bf(&s, P0, &EPHARAS_WARDEN);
    let giant = bf(&s, P1, &ALPINE_GRIZZLY);
    assert!(activate(&s, P0, w, 0, vec![obj(giant)], Payment::from_pool()).is_err());
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&activate(&s, P0, w, 0, vec![obj(b)], Payment::from_pool()).unwrap());
    assert!(s.object(b).unwrap().tapped);
}

// ----- Evangel of Heliod -----

#[test]
fn evangel_of_heliod_counts_devotion_to_white() {
    let s = Scenario::new()
        .battlefield(P0, &[COURIER_GRIFFIN])
        .hand(P0, &[EVANGEL_OF_HELIOD])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast_pool(&s, &EVANGEL_OF_HELIOD, vec![]));
    // Courier Griffin {3}{W} plus Evangel {4}{W}{W}: three {W}.
    assert_eq!(count_named(&s, P0, "Soldier Token"), 3);
}

// ----- Elspeth, Sun's Champion -----

#[test]
fn elspeth_suns_champion_plus_makes_three_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_SUNS_CHAMPION])
        .active_player(P0)
        .build();
    let e = bf(&s, P0, &ELSPETH_SUNS_CHAMPION);
    let i = ability_index(&s, e, "three 1/1");
    let s = settle(&activate(&s, P0, e, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Soldier Token"), 3);
}

#[test]
fn elspeth_suns_champion_minus_three_destroys_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_SUNS_CHAMPION, ALPINE_GRIZZLY])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P0)
        .build();
    let e = bf(&s, P0, &ELSPETH_SUNS_CHAMPION);
    let i = ability_index(&s, e, "power 4 or greater");
    let s = settle(&activate(&s, P0, e, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Heroic: Fabled Hero, Favored Hoplite -----

fn plus_counters(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

#[test]
fn fabled_hero_gets_a_counter_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[FABLED_HERO])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let h = bf(&s, P0, &FABLED_HERO);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(h)]));
    assert_eq!(plus_counters(&s, h), 1);
    assert!(s.has_keyword(h, Keyword::DoubleStrike));
}

#[test]
fn fabled_hero_ignores_spells_that_target_something_else() {
    let s = Scenario::new()
        .battlefield(P0, &[FABLED_HERO, BEAR_CUB])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let h = bf(&s, P0, &FABLED_HERO);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(b)]));
    assert_eq!(plus_counters(&s, h), 0);
}

#[test]
fn favored_hoplite_grows_and_prevents_damage_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FAVORED_HOPLITE])
        .hand(P0, &[BATTLEWISE_VALOR, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let h = bf(&s, P0, &FAVORED_HOPLITE);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(h)]));
    assert_eq!(plus_counters(&s, h), 1);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(h)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FAVORED_HOPLITE).is_some());
}

// ----- Gift of Immortality -----

#[test]
fn gift_of_immortality_returns_the_creature_and_then_the_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GIFT_OF_IMMORTALITY, LIGHTNING_BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GIFT_OF_IMMORTALITY, vec![obj(b)]));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![obj(b)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let b2 = bf(&s, P0, &BEAR_CUB);
    assert!(s.find_on_battlefield(P0, &GIFT_OF_IMMORTALITY).is_none());
    let s = through_end_step(&s);
    let aura = bf(&s, P0, &GIFT_OF_IMMORTALITY);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(b2));
}

// ----- Glare of Heresy -----

#[test]
fn glare_of_heresy_exiles_only_white_permanents() {
    let s = Scenario::new()
        .battlefield(P1, &[COURIER_GRIFFIN, BEAR_CUB])
        .hand(P0, &[GLARE_OF_HERESY])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &GLARE_OF_HERESY,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let g = bf(&s, P1, &COURIER_GRIFFIN);
    let s = settle(&cast_pool(&s, &GLARE_OF_HERESY, vec![obj(g)]));
    assert!(s.find_on_battlefield(P1, &COURIER_GRIFFIN).is_none());
}

// ----- Heliod, God of the Sun -----

#[test]
fn heliod_is_not_a_creature_below_five_devotion_and_gives_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_GOD_OF_THE_SUN, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let h = bf(&s, P0, &HELIOD_GOD_OF_THE_SUN);
    assert!(!s.is_creature(h));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Vigilance));
    let i = ability_index(&s, h, "Cleric");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Cleric Token"), 1);
}

#[test]
fn heliod_is_a_creature_at_five_devotion() {
    // Heliod {3}{W} (1) + Evangel {4}{W}{W} (2) + Fabled Hero {1}{W}{W} (2).
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_GOD_OF_THE_SUN, EVANGEL_OF_HELIOD])
        .build();
    assert!(!s.is_creature(bf(&s, P0, &HELIOD_GOD_OF_THE_SUN)));
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_GOD_OF_THE_SUN, EVANGEL_OF_HELIOD, FABLED_HERO])
        .build();
    assert!(s.is_creature(bf(&s, P0, &HELIOD_GOD_OF_THE_SUN)));
}

// ----- Lagonna-Band Elder -----

#[test]
fn lagonna_band_elder_gains_life_only_with_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_GOD_OF_THE_SUN])
        .hand(P0, &[LAGONNA_BAND_ELDER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast_pool(&s, &LAGONNA_BAND_ELDER, vec![]));
    assert_eq!(life(&s, P0), 23);
    let s = Scenario::new()
        .hand(P0, &[LAGONNA_BAND_ELDER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast_pool(&s, &LAGONNA_BAND_ELDER, vec![]));
    assert_eq!(life(&s, P0), 20);
}

// ----- Last Breath -----

#[test]
fn last_breath_exiles_small_creatures_and_its_controller_gains_four() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .hand(P0, &[LAST_BREATH])
        .mana(P0, ManaType::White, 2)
        .build();
    let big = bf(&s, P1, &ALPINE_GRIZZLY);
    assert!(try_cast(&s, P0, &LAST_BREATH, vec![obj(big)], Payment::from_pool()).is_err());
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &LAST_BREATH, vec![obj(b)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(life(&s, P1), 24);
    assert_eq!(life(&s, P0), 20);
}

// ----- Leonin Snarecaster -----

#[test]
fn leonin_snarecaster_may_tap_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LEONIN_SNARECASTER])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &LEONIN_SNARECASTER, vec![]));
    let s = targets(&s, vec![obj(b)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.object(b).unwrap().tapped);
}

// ----- Ordeal of Heliod -----

#[test]
fn ordeal_of_heliod_grows_the_creature_and_is_sacrificed_at_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[ORDEAL_OF_HELIOD])
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ORDEAL_OF_HELIOD, vec![obj(b)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[b], P1);
    let s = settle(&s);
    assert_eq!(plus_counters(&s, b), 3);
    assert!(s.find_on_battlefield(P0, &ORDEAL_OF_HELIOD).is_none());
    assert_eq!(life(&s, P0), 30);
}

// ----- Phalanx Leader -----

#[test]
fn phalanx_leader_puts_a_counter_on_each_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PHALANX_LEADER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let l = bf(&s, P0, &PHALANX_LEADER);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(l)]));
    assert_eq!(plus_counters(&s, l), 1);
    assert_eq!(plus_counters(&s, mine), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

// ----- Ray of Dissolution -----

#[test]
fn ray_of_dissolution_destroys_an_enchantment_and_gains_three() {
    let s = Scenario::new()
        .battlefield(P1, &[BIDENT_OF_THASSA, BEAR_CUB])
        .hand(P0, &[RAY_OF_DISSOLUTION])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &RAY_OF_DISSOLUTION,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let e = bf(&s, P1, &BIDENT_OF_THASSA);
    let s = settle(&cast_pool(&s, &RAY_OF_DISSOLUTION, vec![obj(e)]));
    assert!(s.find_on_battlefield(P1, &BIDENT_OF_THASSA).is_none());
    assert_eq!(life(&s, P0), 23);
}

// ----- Scholar of Athreos -----

#[test]
fn scholar_of_athreos_drains_for_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHOLAR_OF_ATHREOS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let c = bf(&s, P0, &SCHOLAR_OF_ATHREOS);
    let s = settle(&activate(&s, P0, c, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
}

// ----- Setessan Battle Priest -----

#[test]
fn setessan_battle_priest_gains_two_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_BATTLE_PRIEST])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let p = bf(&s, P0, &SETESSAN_BATTLE_PRIEST);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(p)]));
    assert_eq!(life(&s, P0), 22);
}

// ----- Setessan Griffin -----

#[test]
fn setessan_griffin_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SETESSAN_GRIFFIN])
        .mana(P0, ManaType::Green, 8)
        .build();
    let g = bf(&s, P0, &SETESSAN_GRIFFIN);
    let i = ability_index(&s, g, "+2/+2");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(g), Some(5));
    assert!(activate(&s, P0, g, i, vec![], Payment::from_pool()).is_err());
}

// ----- Vanilla creatures -----

#[test]
fn silent_artisan_and_traveling_philosopher_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_ARTISAN, TRAVELING_PHILOSOPHER])
        .build();
    assert_eq!(s.power(bf(&s, P0, &SILENT_ARTISAN)), Some(3));
    assert_eq!(s.toughness(bf(&s, P0, &SILENT_ARTISAN)), Some(5));
    assert_eq!(s.power(bf(&s, P0, &TRAVELING_PHILOSOPHER)), Some(2));
}

// ----- Soldier of the Pantheon -----

#[test]
fn soldier_of_the_pantheon_gains_life_for_opponents_multicolored_spells_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOLDIER_OF_THE_PANTHEON])
        .hand(P1, &[LIGHTNING_HELIX, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::White, 1)
        .build();
    let me = Target::Player(P1);
    let helix = s.find_in_hand(P1, &LIGHTNING_HELIX).unwrap();
    let s = settle(&cast_from(&s, P1, helix, vec![me], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 21);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P1, bolt, vec![me], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 21, "a mono-colored spell doesn't trigger it");
}

// ----- Vanquish the Foul -----

#[test]
fn vanquish_the_foul_destroys_only_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .hand(P0, &[VANQUISH_THE_FOUL])
        .mana(P0, ManaType::White, 6)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &VANQUISH_THE_FOUL,
            vec![obj(b)],
            Payment::from_pool()
        )
        .is_err()
    );
    let g = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = settle(&cast_pool(&s, &VANQUISH_THE_FOUL, vec![obj(g)]));
    assert!(s.find_on_battlefield(P1, &ALPINE_GRIZZLY).is_none());
}

// ----- Wingsteed Rider -----

#[test]
fn wingsteed_rider_gets_a_counter_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[WINGSTEED_RIDER])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let r = bf(&s, P0, &WINGSTEED_RIDER);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(r)]));
    assert_eq!(plus_counters(&s, r), 1);
}

// ----- Cavalry Pegasus -----

#[test]
fn cavalry_pegasus_gives_attacking_humans_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALRY_PEGASUS, TRAVELING_PHILOSOPHER, BEAR_CUB])
        .build();
    let p = bf(&s, P0, &CAVALRY_PEGASUS);
    let h = bf(&s, P0, &TRAVELING_PHILOSOPHER);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[p, h, b], P1);
    let s = settle(&s);
    assert!(s.has_keyword(h, Keyword::Flying));
    assert!(!s.has_keyword(b, Keyword::Flying));
}

// ----- Decorated Griffin -----

#[test]
fn decorated_griffin_prevents_one_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DECORATED_GRIFFIN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .active_player(P1)
        .build();
    let g = bf(&s, P0, &DECORATED_GRIFFIN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::White, 2);
    let i = ability_index(&s, g, "Prevent");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(life(&s, P0), 19);
}
// ----- Celestial Archon -----

#[test]
fn celestial_archon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&CELESTIAL_ARCHON, "{5}{W}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.toughness(bear), Some(2 + 4));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn celestial_archon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&CELESTIAL_ARCHON, "{3}{W}{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(4));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

// ----- Heliod's Emissary -----

#[test]
fn heliods_emissary_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&HELIODS_EMISSARY, "{6}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
}

#[test]
fn heliods_emissary_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&HELIODS_EMISSARY, "{3}{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
}

// ----- Hopeful Eidolon -----

#[test]
fn hopeful_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&HOPEFUL_EIDOLON, "{3}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn hopeful_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&HOPEFUL_EIDOLON, "{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

// ----- Observant Alseid -----

#[test]
fn observant_alseid_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&OBSERVANT_ALSEID, "{4}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn observant_alseid_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&OBSERVANT_ALSEID, "{2}{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Heliod's Emissary: whenever the creature it enchants attacks, tap a
/// creature an opponent controls; cast as a creature it triggers itself.
#[test]
fn heliods_emissary_bestowed_trigger_taps_on_enchanted_attack() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[HELIODS_EMISSARY]),
        P0,
        "{6}{W}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_bestowed(&s, P0, &HELIODS_EMISSARY, bear);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = targets(&s, vec![obj(giant)]);
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
}

#[test]
fn heliods_emissary_as_a_creature_triggers_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIODS_EMISSARY])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let emissary = bf(&s, P0, &HELIODS_EMISSARY);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[emissary], P1);
    let s = targets(&s, vec![obj(giant)]);
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
}

#[test]
fn heliods_emissary_trigger_ignores_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIODS_EMISSARY, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty(), "no trigger for an unenchanted attacker");
}

// ----- Hundred-Handed One -----

/// P1 attacks P0's Hundred-Handed One's side with two bears; P0's giant may
/// or may not have gone monstrous first. Returns the state at P0's block
/// declaration with the giant and the two attackers.
fn hundred_handed_defends(monstrous: bool) -> (GameState, ObjectId, Vec<ObjectId>) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HUNDRED_HANDED_ONE])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::White, 6)
        .build();
    let giant = bf(&s, P0, &HUNDRED_HANDED_ONE);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let mut s = s;
    if monstrous {
        s = act(&s, GameAction::pass(P1));
        let i = ability_index(&s, giant, "Monstrosity 3");
        s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap());
    }
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &bears, P0);
    (to_declare_blockers(&s), giant, bears)
}

#[test]
fn hundred_handed_one_blocks_only_one_creature_until_monstrous() {
    let (s, giant, bears) = hundred_handed_defends(false);
    assert!(!is_monstrous(&s, giant));
    assert!(!s.has_keyword(giant, Keyword::Reach));
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    assert!(try_declare_blocks(&s, P0, &[(giant, bears[0]), (giant, bears[1])]).is_err());
    assert!(try_declare_blocks(&s, P0, &[(giant, bears[0])]).is_ok());
}

#[test]
fn hundred_handed_one_monstrous_has_reach_and_blocks_many() {
    let (s, giant, bears) = hundred_handed_defends(true);
    assert!(is_monstrous(&s, giant));
    assert_eq!(plus_counters(&s, giant), 3);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(6), Some(8)));
    assert!(s.has_keyword(giant, Keyword::Reach));
    assert!(try_declare_blocks(&s, P0, &[(giant, bears[0]), (giant, bears[1])]).is_ok());
}

// Ruling: nothing happens if the creature is already monstrous.
#[test]
fn hundred_handed_one_second_monstrosity_adds_no_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNDRED_HANDED_ONE])
        .mana(P0, ManaType::White, 12)
        .build();
    let giant = bf(&s, P0, &HUNDRED_HANDED_ONE);
    let i = ability_index(&s, giant, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, giant), 3);
}

/// Gift of Immortality on a melded creature: both cards return (731.3c), and
/// the Aura on the one it can enchant.
#[test]
fn gift_of_immortality_on_a_melded_creature() {
    let (s, melded) = with_hanweir_melded(Scenario::new().hand(P0, &[GIFT_OF_IMMORTALITY, MURDER]));
    let on = vec![Target::Object(melded)];
    let s = play(&s, P0, &GIFT_OF_IMMORTALITY, on.clone());
    let s = resolve_stack(&play(&s, P0, &MURDER, on));
    assert!(s.find_on_battlefield(P0, &HANWEIR_BATTLEMENTS).is_some());
    let garrison = bf(&s, P0, &HANWEIR_GARRISON);
    let s = through_end_step(&s);
    let gift = s.object(bf(&s, P0, &GIFT_OF_IMMORTALITY)).unwrap();
    assert_eq!(gift.attached_to, Some(garrison));
}

/// A bestowed Aura whose creature dies is a creature at once (702.103f):
/// Crusader of Odric, 3/3 and dealt 2 damage, still counts three creatures
/// as the two others it was counting die.
#[test]
fn bestowed_auras_are_creatures_as_soon_as_their_creature_is_gone() {
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CRUSADER_OF_ODRIC, MEMNITE, MEMNITE])
        .hand(P0, &[HOPEFUL_EIDOLON, HOPEFUL_EIDOLON, PYROCLASM])
        .build();
    for memnite in s.find_all_on_battlefield(P0, &MEMNITE) {
        s = cast_bestowed(&s, P0, &HOPEFUL_EIDOLON, memnite);
    }
    let crusader = bf(&s, P0, &CRUSADER_OF_ODRIC);
    assert_eq!(pt(&s, crusader), (3, 3));
    let s = play(&s, P0, &PYROCLASM, vec![]);
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
    assert_eq!(pt(&s, crusader), (3, 3));
}
