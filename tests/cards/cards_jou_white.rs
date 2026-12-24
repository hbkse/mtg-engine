//! Behaviour tests for the white Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Sightless Brawler -----

#[test]
fn sightless_brawler_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&SIGHTLESS_BRAWLER, "{4}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 2));
}

#[test]
fn sightless_brawler_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&SIGHTLESS_BRAWLER, "{1}{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(2));
}

// Sightless Brawler: neither it nor the creature it enchants can attack alone.
#[test]
fn sightless_brawler_cant_attack_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGHTLESS_BRAWLER, BEAR_CUB])
        .build();
    let brawler = s.find_on_battlefield(P0, &SIGHTLESS_BRAWLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[brawler], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[brawler, bear], P1).is_ok());
}

#[test]
fn sightless_brawler_bestowed_creature_cant_attack_alone() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[SIGHTLESS_BRAWLER]),
        P0,
        "{4}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = cast_bestowed(&s, P0, &SIGHTLESS_BRAWLER, bears[0]);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears[0]], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bears[1]], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[bears[0], bears[1]], P1).is_ok());
}

// ----- Shared helpers -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Casts Mortal's Ardor ({W}) at `target`, so a heroic trigger of the
/// target goes on the stack above the spell, and resolves everything.
fn pump_target(s: &GameState, target: ObjectId) -> GameState {
    settle(&cast_pool(s, &MORTALS_ARDOR, vec![obj(target)]))
}

// ----- Aegis of the Gods -----

#[test]
fn aegis_of_the_gods_gives_its_controller_hexproof() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AEGIS_OF_THE_GODS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    // The opponent can't target P0, but can target P0's creature.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let aegis = bf(&s, P0, &AEGIS_OF_THE_GODS);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(aegis)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // P1 itself isn't protected.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn aegis_of_the_gods_is_a_2_1_enchantment_creature() {
    let (s, id) = cast_creature(&AEGIS_OF_THE_GODS, "{1}{W}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    assert!(
        s.characteristics(id)
            .unwrap()
            .types
            .contains(&CardType::Enchantment)
    );
}

// ----- Ajani's Presence -----

#[test]
fn ajanis_presence_one_target_costs_only_w() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AJANIS_PRESENCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &AJANIS_PRESENCE, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

#[test]
fn ajanis_presence_each_extra_target_costs_2w_more() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .hand(P0, &[AJANIS_PRESENCE]),
        P0,
        "{4}{W}{W}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let three: Vec<Target> = bears.iter().map(|b| obj(*b)).collect();
    // Two targets would cost {2}{W}{W}: three need {4}{W}{W}{W}.
    let two_only = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .hand(P0, &[AJANIS_PRESENCE]),
        P0,
        "{2}{W}{W}",
    )
    .build();
    let three2: Vec<Target> = two_only
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .iter()
        .map(|b| obj(*b))
        .collect();
    assert!(
        try_cast(
            &two_only,
            P0,
            &AJANIS_PRESENCE,
            three2.clone(),
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &two_only,
            P0,
            &AJANIS_PRESENCE,
            three2[..2].to_vec(),
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = settle(&cast_pool(&s, &AJANIS_PRESENCE, three));
    for b in bears {
        assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(3)));
        assert!(s.has_keyword(b, Keyword::Indestructible));
    }
}

// Ruling: zero targets is legal.
#[test]
fn ajanis_presence_can_be_cast_with_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[AJANIS_PRESENCE])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast_pool(&s, &AJANIS_PRESENCE, vec![]));
    assert!(s.stack.is_empty());
}

// Ruling: with one target illegal on resolution it still affects the legal one.
#[test]
fn ajanis_presence_affects_only_the_legal_targets() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .active_player(P0)
            .hand(P0, &[AJANIS_PRESENCE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1),
        P0,
        "{2}{W}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = cast_pool(&s, &AJANIS_PRESENCE, vec![obj(bears[0]), obj(bears[1])]);
    let s = act(&s, GameAction::pass(P0));
    // P1 kills the first bear in response.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bears[0])],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.object(bears[0]).is_none());
    assert_eq!(
        (s.power(bears[1]), s.toughness(bears[1])),
        (Some(3), Some(3))
    );
}

// ----- Akroan Mastiff -----

#[test]
fn akroan_mastiff_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_MASTIFF])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let mastiff = bf(&s, P0, &AKROAN_MASTIFF);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, mastiff, "Tap target creature");
    assert!(activate(&s, P0, mastiff, i, vec![], Payment::from_pool()).is_err());
    let s =
        resolve_top(&activate(&s, P0, mastiff, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(mastiff).unwrap().tapped);
}

#[test]
fn akroan_mastiff_needs_w() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_MASTIFF])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mastiff = bf(&s, P0, &AKROAN_MASTIFF);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, mastiff, "Tap target creature");
    assert!(activate(&s, P0, mastiff, i, vec![obj(bear)], Payment::from_pool()).is_err());
}

// ----- Dawnbringer Charioteers -----

#[test]
fn dawnbringer_charioteers_has_flying_and_lifelink() {
    let (s, id) = cast_creature(&DAWNBRINGER_CHARIOTEERS, "{2}{W}{W}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

#[test]
fn dawnbringer_charioteers_heroic_grows_once_per_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNBRINGER_CHARIOTEERS, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR, MORTALS_ARDOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let c = bf(&s, P0, &DAWNBRINGER_CHARIOTEERS);
    let bear = bf(&s, P0, &BEAR_CUB);
    // A spell targeting another creature doesn't trigger it.
    let s = pump_target(&s, bear);
    assert_eq!(plus_counters(&s, c), 0);
    let s = pump_target(&s, c);
    assert_eq!(plus_counters(&s, c), 1);
    assert_eq!(
        (s.power(c), s.toughness(c)),
        (Some(2 + 1 + 1), Some(4 + 1 + 1))
    );
}

// ----- Lagonna-Band Trailblazer -----

#[test]
fn lagonna_band_trailblazer_grows_when_targeted_by_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LAGONNA_BAND_TRAILBLAZER])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let t = bf(&s, P0, &LAGONNA_BAND_TRAILBLAZER);
    assert_eq!((s.power(t), s.toughness(t)), (Some(0), Some(4)));
    let s = pump_target(&s, t);
    assert_eq!(plus_counters(&s, t), 1);
    assert_eq!((s.power(t), s.toughness(t)), (Some(2), Some(6)));
}

// Heroic only triggers for spells: an opponent's spell doesn't ("you cast").
#[test]
fn lagonna_band_trailblazer_ignores_the_opponents_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LAGONNA_BAND_TRAILBLAZER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &LAGONNA_BAND_TRAILBLAZER);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(t)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, t), 0);
}

// ----- Dictate of Heliod -----

#[test]
fn dictate_of_heliod_gives_my_creatures_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[DICTATE_OF_HELIOD, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(4)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
}

#[test]
fn dictate_of_heliod_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DICTATE_OF_HELIOD])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &DICTATE_OF_HELIOD, vec![], Payment::from_pool()).is_ok());
}

// ----- Eidolon of Rhetoric -----

#[test]
fn eidolon_of_rhetoric_limits_each_player_to_one_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_RHETORIC])
        .hand(P0, &[MORTALS_ARDOR, MORTALS_ARDOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let e = bf(&s, P0, &EIDOLON_OF_RHETORIC);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(e)]);
    assert!(try_cast(&s, P0, &MORTALS_ARDOR, vec![obj(e)], Payment::from_pool()).is_err());
}

// Ruling: it counts the whole turn, even spells cast before it was there.
#[test]
fn eidolon_of_rhetoric_counts_spells_cast_before_it_arrived() {
    let s = Scenario::new()
        .hand(P0, &[EIDOLON_OF_RHETORIC, MORTALS_ARDOR])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_pool(&s, &EIDOLON_OF_RHETORIC, vec![]));
    let e = bf(&s, P0, &EIDOLON_OF_RHETORIC);
    assert!(try_cast(&s, P0, &MORTALS_ARDOR, vec![obj(e)], Payment::from_pool()).is_err());
}

#[test]
fn eidolon_of_rhetoric_limits_the_opponent_too() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_RHETORIC])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// Each player has their own count.
#[test]
fn eidolon_of_rhetoric_counts_each_player_separately() {
    let s = Scenario::new()
        .battlefield(P0, &[EIDOLON_OF_RHETORIC, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(bear)]);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Font of Vigor -----

#[test]
fn font_of_vigor_sacrifices_for_seven_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FONT_OF_VIGOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let f = bf(&s, P0, &FONT_OF_VIGOR);
    let i = ability_index(&s, f, "gain 7 life");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 27);
    assert!(s.object(f).is_none());
}

#[test]
fn font_of_vigor_needs_its_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FONT_OF_VIGOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let f = bf(&s, P0, &FONT_OF_VIGOR);
    let i = ability_index(&s, f, "gain 7 life");
    assert!(activate(&s, P0, f, i, vec![], Payment::from_pool()).is_err());
}

// ----- Leonin Iconoclast -----

#[test]
fn leonin_iconoclast_destroys_an_enchantment_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONIN_ICONOCLAST])
        .battlefield(P1, &[NYX_FLEECE_RAM, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let l = bf(&s, P0, &LEONIN_ICONOCLAST);
    let ram = bf(&s, P1, &NYX_FLEECE_RAM);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(l)]);
    let s = choose_targets(&s, P0, vec![obj(ram)]);
    let s = settle(&s);
    assert!(s.object(ram).is_none(), "the Ram was destroyed");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn leonin_iconoclast_has_no_target_among_plain_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONIN_ICONOCLAST, NYX_FLEECE_RAM])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let l = bf(&s, P0, &LEONIN_ICONOCLAST);
    // Only the opponent's enchantment creatures: none, and P0's own Ram
    // isn't a legal target, so the trigger is removed.
    let s = settle(&cast_pool(&s, &MORTALS_ARDOR, vec![obj(l)]));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &NYX_FLEECE_RAM).is_some());
}

// ----- Nyx-Fleece Ram -----

#[test]
fn nyx_fleece_ram_gains_life_each_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[NYX_FLEECE_RAM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.stack.is_empty()
    });
    // It's P1's upkeep first: no life for P0.
    assert_eq!(life(&s, P0), 20);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(life(&s, P0), 21);
}

// ----- Skyspear Cavalry -----

#[test]
fn skyspear_cavalry_has_flying_and_double_strike() {
    let (s, id) = cast_creature(&SKYSPEAR_CAVALRY, "{3}{W}{W}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

// ----- Supply-Line Cranes -----

#[test]
fn supply_line_cranes_puts_a_counter_on_a_target_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SUPPLY_LINE_CRANES]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SUPPLY_LINE_CRANES, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert_eq!(plus_counters(&s, bear), 1);
}

#[test]
fn supply_line_cranes_may_target_itself() {
    let s = pool_for(
        Scenario::new().hand(P0, &[SUPPLY_LINE_CRANES]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &SUPPLY_LINE_CRANES, vec![]));
    let c = bf(&s, P0, &SUPPLY_LINE_CRANES);
    // The Cranes is the only creature: the trigger needn't ask.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(c)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(plus_counters(&s, c), 1);
    assert!(s.has_keyword(c, Keyword::Flying));
}

// ----- Tethmos High Priest -----

#[test]
fn tethmos_high_priest_returns_a_cheap_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[TETHMOS_HIGH_PRIEST])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let h = bf(&s, P0, &TETHMOS_HIGH_PRIEST);
    let bear_card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(h)]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(bear_card)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn tethmos_high_priest_cant_return_an_expensive_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TETHMOS_HIGH_PRIEST])
        .graveyard(P0, &[QUARRY_COLOSSUS])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let h = bf(&s, P0, &TETHMOS_HIGH_PRIEST);
    let s = settle(&cast_pool(&s, &MORTALS_ARDOR, vec![obj(h)]));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &QUARRY_COLOSSUS).is_none());
    assert!(s.find_in_graveyard(P0, &QUARRY_COLOSSUS).is_some());
}

// ----- Stonewise Fortifier -----

/// P1 attacks with two Bear Cubs, P0's Fortifier blocks the first and P0
/// activates its ability at `shield` (0 or 1: which bear); returns the
/// state after combat damage.
fn fortifier_blocks_with_shield_on(shield: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[STONEWISE_FORTIFIER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let f = bf(&s, P0, &STONEWISE_FORTIFIER);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears[0]], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, f, bears[0]);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, f, "Prevent all damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![obj(bears[shield])],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    (s, f)
}

#[test]
fn stonewise_fortifier_prevents_damage_from_the_chosen_creature() {
    // The shield is on the bear that fights it: the Fortifier survives.
    let (s, f) = fortifier_blocks_with_shield_on(0);
    assert!(s.object(f).is_some());
    assert_eq!(s.object(f).unwrap().damage, 0);
}

#[test]
fn stonewise_fortifier_ignores_damage_from_other_creatures() {
    // The shield is on the other bear: the fighting bear kills the Fortifier.
    let (s, f) = fortifier_blocks_with_shield_on(1);
    assert!(s.object(f).is_none());
}

// ----- Armament of Nyx -----

#[test]
fn armament_of_nyx_gives_an_enchantment_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTGUARD_ALSEIDS])
        .attached(P0, &ARMAMENT_OF_NYX, P0, &HARVESTGUARD_ALSEIDS)
        .build();
    let h = bf(&s, P0, &HARVESTGUARD_ALSEIDS);
    assert!(s.has_keyword(h, Keyword::DoubleStrike));
    // The enchanted Alseids deals damage twice: 2 + 2.
    let s = hit_unblocked(&s, h);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 20 - 4);
}

#[test]
fn armament_of_nyx_prevents_damage_from_a_nonenchantment_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ARMAMENT_OF_NYX, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
    let s = hit_unblocked(&s, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 20, "its damage is prevented");
}

#[test]
fn armament_of_nyx_can_be_cast_on_any_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ARMAMENT_OF_NYX])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ARMAMENT_OF_NYX, vec![obj(bear)]));
    let aura = bf(&s, P0, &ARMAMENT_OF_NYX);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
}

// ----- Deicide -----

#[test]
fn deicide_exiles_a_god_and_every_card_with_its_name() {
    let s = Scenario::new()
        .battlefield(P1, &[HELIOD_GOD_OF_THE_SUN])
        .hand(P1, &[HELIOD_GOD_OF_THE_SUN, BEAR_CUB])
        .graveyard(P1, &[HELIOD_GOD_OF_THE_SUN])
        .library(P1, &[BEAR_CUB, HELIOD_GOD_OF_THE_SUN, BEAR_CUB])
        .hand(P0, &[DEICIDE])
        .mana(P0, ManaType::White, 2)
        .build();
    let god = bf(&s, P1, &HELIOD_GOD_OF_THE_SUN);
    let s = cast_pool(&s, &DEICIDE, vec![obj(god)]);
    let s = resolve_top(&s);
    // Choose every Heliod in the graveyard, hand and library.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let s = choose(&s, P0, candidates);
    assert!(s.pending.is_none());
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s
                .object(**id)
                .is_some_and(|o| o.card.name == "Heliod, God of the Sun"))
            .count(),
        4
    );
    assert!(s.find_in_hand(P1, &HELIOD_GOD_OF_THE_SUN).is_none());
    assert!(s.find_in_graveyard(P1, &HELIOD_GOD_OF_THE_SUN).is_none());
    assert!(find_in_library(&s, P1, &HELIOD_GOD_OF_THE_SUN).is_none());
    // Other cards stay.
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
}

// Ruling: you may leave cards with that name where they are.
#[test]
fn deicide_may_leave_cards_with_that_name() {
    let s = Scenario::new()
        .battlefield(P1, &[HELIOD_GOD_OF_THE_SUN])
        .hand(P1, &[HELIOD_GOD_OF_THE_SUN])
        .hand(P0, &[DEICIDE])
        .mana(P0, ManaType::White, 2)
        .build();
    let god = bf(&s, P1, &HELIOD_GOD_OF_THE_SUN);
    let s = resolve_top(&cast_pool(&s, &DEICIDE, vec![obj(god)]));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P1, &HELIOD_GOD_OF_THE_SUN).is_some());
    assert!(s.find_on_battlefield(P1, &HELIOD_GOD_OF_THE_SUN).is_none());
}

#[test]
fn deicide_searches_only_for_a_god() {
    let s = Scenario::new()
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .hand(P1, &[GLORIOUS_ANTHEM])
        .library(P1, &[GLORIOUS_ANTHEM])
        .hand(P0, &[DEICIDE])
        .mana(P0, ManaType::White, 2)
        .build();
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    let s = settle(&cast_pool(&s, &DEICIDE, vec![obj(anthem)]));
    assert!(s.pending.is_none(), "no search for a non-God");
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_in_hand(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(find_in_library(&s, P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn deicide_targets_only_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DEICIDE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &DEICIDE, vec![obj(bear)], Payment::from_pool()).is_err());
}

// ----- Godsend -----

fn choice_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

/// Answers "you may exile one of those creatures" with yes; the engine asks
/// which only when there's more than one.
fn godsend_exile_yes(s: &GameState) -> GameState {
    let s = option(s, P0, 1);
    match s.pending {
        Some(_) => {
            let c = choice_candidates(&s);
            choose(&s, P0, vec![c[0]])
        }
        None => s,
    }
}

/// P0's Bear Cub carries Godsend (a 5/5) and attacks; P1 blocks with
/// `blockers` Bear Cubs. Returns the state with Godsend's trigger on the
/// stack, and P0's attacker.
fn godsend_attacks_into_blocks(blockers: usize) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .battlefield(P1, &vec![BEAR_CUB; blockers])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    let pairs: Vec<_> = theirs.iter().map(|b| (*b, mine)).collect();
    (
        act(
            &s,
            GameAction::declare_blockers(
                P1,
                pairs
                    .iter()
                    .map(|(b, a)| BlockDeclaration {
                        blocker: *b,
                        attacker: *a,
                    })
                    .collect(),
            )
            .build(),
        ),
        mine,
    )
}

#[test]
fn godsend_gives_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
}

#[test]
fn godsend_exiles_a_creature_that_blocks_the_equipped_creature() {
    let (s, _) = godsend_attacks_into_blocks(1);
    assert_eq!(s.stack.len(), 1, "Godsend's trigger");
    let s = resolve_top(&s);
    let s = godsend_exile_yes(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn godsend_triggers_once_however_many_creatures_block() {
    let (s, mine) = godsend_attacks_into_blocks(2);
    assert_eq!(s.stack.len(), 1, "one trigger for two blockers");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let candidates = choice_candidates(&s);
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![candidates[0]]);
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
    assert!(s.object(mine).is_some());
}

#[test]
fn godsend_may_decline_to_exile() {
    let (s, _) = godsend_attacks_into_blocks(1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(exiled_owned_by(&s, P1).is_empty());
}

#[test]
fn godsend_exiles_an_attacker_the_equipped_creature_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[theirs], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, mine, theirs);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = godsend_exile_yes(&s);
    assert!(s.object(theirs).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn godsend_doesnt_trigger_for_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let equipped = s
        .objects_matching(&ObjectFilter::creature().equipped(true), P0, None)
        .first()
        .copied()
        .unwrap();
    let other = bears.into_iter().find(|b| *b != equipped).unwrap();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[other], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, theirs, other);
    assert!(s.stack.is_empty());
}

// Your opponents can't cast spells with the same name as a card exiled with it.
#[test]
fn godsend_stops_opponents_casting_the_exiled_name() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST])
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = s
        .objects_matching(&ObjectFilter::creature(), P1, None)
        .into_iter()
        .find(|id| s.object(*id).unwrap().controller == P1)
        .unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, theirs, mine);
    let s = resolve_top(&s);
    let s = godsend_exile_yes(&s);
    // Into P1's own turn, with its precombat main phase's priority.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(try_cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)).is_err());
    // It's no restriction on its controller: P0 may cast one (on its turn).
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

// Control: with nothing exiled, the same cast is legal.
#[test]
fn godsend_allows_the_name_when_nothing_was_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GODSEND, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST])
        .hand(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = s
        .objects_matching(&ObjectFilter::creature(), P1, None)
        .into_iter()
        .find(|id| s.object(*id).unwrap().controller == P1)
        .unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[mine], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, theirs, mine);
    let s = option(&resolve_top(&s), P0, 0);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(try_cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests)).is_ok());
}

// ----- Harvestguard Alseids -----

/// P0's Alseids is out; P0 casts an enchantment (Glorious Anthem) whose
/// constellation trigger targets `target`.
#[test]
fn harvestguard_alseids_prevents_damage_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTGUARD_ALSEIDS, BEAR_CUB])
        .hand(P0, &[GLORIOUS_ANTHEM])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &GLORIOUS_ANTHEM, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    // The bear (now a 3/3) takes no damage from a Bolt this turn.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn harvestguard_alseids_triggers_for_itself_entering() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[HARVESTGUARD_ALSEIDS]),
        P0,
        "{2}{W}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &HARVESTGUARD_ALSEIDS, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert!(s.stack.is_empty());
}

#[test]
fn harvestguard_alseids_ignores_other_permanents_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTGUARD_ALSEIDS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

// ----- Launch the Fleet -----

#[test]
fn launch_the_fleet_creates_a_soldier_when_a_target_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[LAUNCH_THE_FLEET])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    // Two targets: {W} plus {1}.
    let s = settle(&cast_pool(
        &s,
        &LAUNCH_THE_FLEET,
        vec![obj(bears[0]), obj(bears[1])],
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &bears, P1);
    let s = settle(&s);
    let soldiers: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .collect();
    assert_eq!(soldiers.len(), 2, "one per attacking target");
    for t in &soldiers {
        assert!(t.tapped);
        assert!(
            s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
                .contains(&t.id)
        );
    }
}

#[test]
fn launch_the_fleet_gives_nothing_to_creatures_that_dont_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[LAUNCH_THE_FLEET])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &LAUNCH_THE_FLEET, vec![obj(bears[0])]));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears[1]], P1);
    let s = settle(&s);
    assert!(
        !s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Soldier Token")
    );
}

#[test]
fn launch_the_fleet_costs_one_more_per_extra_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[LAUNCH_THE_FLEET])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &LAUNCH_THE_FLEET,
            vec![obj(bears[0]), obj(bears[1])],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &LAUNCH_THE_FLEET,
            vec![obj(bears[0])],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Mortal Obstinacy -----

#[test]
fn mortal_obstinacy_enchants_only_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MORTAL_OBSTINACY])
        .mana(P0, ManaType::White, 1)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &MORTAL_OBSTINACY,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &MORTAL_OBSTINACY, vec![obj(mine)]));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
}

/// P0's enchanted Bear Cub hits P1; P1 controls a Glorious Anthem. Returns
/// the state with the trigger's target prompt or the trigger on the stack.
fn mortal_obstinacy_connects() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MORTAL_OBSTINACY, P0, &BEAR_CUB)
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    // The trigger's target (Mortal Obstinacy is an enchantment too: two
    // choices) is asked as combat damage is dealt.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    choose_targets(&s, P0, vec![obj(anthem)])
}

#[test]
fn mortal_obstinacy_sacrifices_to_destroy_an_enchantment() {
    let s = mortal_obstinacy_connects();
    let s = resolve_top(&s);
    let s = choose(
        &s,
        P0,
        vec![s.find_on_battlefield(P0, &MORTAL_OBSTINACY).unwrap()],
    );
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P0, &MORTAL_OBSTINACY).is_none());
}

#[test]
fn mortal_obstinacy_may_decline_to_sacrifice() {
    let s = mortal_obstinacy_connects();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_on_battlefield(P0, &MORTAL_OBSTINACY).is_some());
}

// ----- Phalanx Formation -----

#[test]
fn phalanx_formation_gives_double_strike_to_each_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[PHALANX_FORMATION]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &PHALANX_FORMATION,
        vec![obj(bears[0]), obj(bears[1])],
    ));
    assert!(s.has_keyword(bears[0], Keyword::DoubleStrike));
    assert!(s.has_keyword(bears[1], Keyword::DoubleStrike));
}

#[test]
fn phalanx_formation_costs_1w_more_per_extra_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[PHALANX_FORMATION]),
        P0,
        "{2}{W}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &PHALANX_FORMATION,
            vec![obj(bears[0]), obj(bears[1])],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &PHALANX_FORMATION, vec![obj(bears[0])]));
    assert!(s.has_keyword(bears[0], Keyword::DoubleStrike));
    assert!(!s.has_keyword(bears[1], Keyword::DoubleStrike));
}

// ----- Quarry Colossus -----

fn colossus_puts_beneath(plains: usize, library: usize) -> (GameState, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &vec![PLAINS; plains])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P1, library)
            .hand(P0, &[QUARRY_COLOSSUS]),
        P0,
        "{5}{W}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &QUARRY_COLOSSUS, vec![]));
    let bear = bf(&s, P1, &BEAR_CUB);
    // The Colossus itself is a creature too: two choices.
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    (settle(&s), bear)
}

#[test]
fn quarry_colossus_puts_a_creature_beneath_the_top_x_cards() {
    let (s, _) = colossus_puts_beneath(2, 5);
    let lib = &s.player(P1).library;
    assert_eq!(lib.len(), 6);
    let pos = lib
        .iter()
        .position(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .unwrap();
    assert_eq!(pos, 2, "beneath the top two cards");
}

#[test]
fn quarry_colossus_with_no_plains_puts_it_on_top() {
    let (s, _) = colossus_puts_beneath(0, 5);
    assert_eq!(
        s.player(P1)
            .library
            .first()
            .map(|id| s.object(*id).unwrap().card.oracle_id.clone()),
        Some(Some(BEAR_CUB))
    );
}

#[test]
fn quarry_colossus_with_too_few_cards_puts_it_on_the_bottom() {
    let (s, _) = colossus_puts_beneath(4, 2);
    let lib = &s.player(P1).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(
        s.object(*lib.last().unwrap()).unwrap().card.oracle_id,
        Some(BEAR_CUB)
    );
}

// ----- Skybind -----

#[test]
fn skybind_exiles_a_permanent_until_the_end_step() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SKYBIND]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &SKYBIND, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    // At the beginning of the next end step it returns under its owner's control.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(exiled_owned_by(&s, P1).is_empty());
}

#[test]
fn skybind_cant_target_an_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[GLORIOUS_ANTHEM])
            .hand(P0, &[SKYBIND]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &SKYBIND, vec![]));
    // Only the Skybind and the Anthem are enchantments: no legal target.
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn skybind_triggers_again_for_each_enchantment_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYBIND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLORIOUS_ANTHEM])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &GLORIOUS_ANTHEM, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}
