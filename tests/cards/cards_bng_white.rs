//! Behaviour tests for the white Born of the Gods (BNG) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Ghostblade Eidolon -----

#[test]
fn ghostblade_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&GHOSTBLADE_EIDOLON, "{5}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn ghostblade_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&GHOSTBLADE_EIDOLON, "{2}{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
}

// ----- Nyxborn Shieldmate -----

#[test]
fn nyxborn_shieldmate_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NYXBORN_SHIELDMATE, "{2}{W}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 2));
}

#[test]
fn nyxborn_shieldmate_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NYXBORN_SHIELDMATE, "{W}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(2));
}

// Eidolon of Countless Battles: +1/+1 for each creature you control and
// +1/+1 for each Aura you control, for it and the enchanted creature.
#[test]
fn eidolon_of_countless_battles_bestowed_counts_creatures_and_auras() {
    let (s, bear, aura) = bestow_on_bear(&EIDOLON_OF_COUNTLESS_BATTLES, "{2}{W}{W}", &BEAR_CUB);
    assert!(!s.is_creature(aura));
    // One creature (the Bear Cub) and one Aura (the Eidolon): +2/+2.
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
}

#[test]
fn eidolon_of_countless_battles_as_a_creature_counts_itself() {
    let (s, id) = cast_creature(&EIDOLON_OF_COUNTLESS_BATTLES, "{1}{W}{W}");
    // Itself is the one creature; it is no Aura.
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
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

/// Answers a pending trigger-target prompt with `t`.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn ids_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Casts `spell` (a one-white-mana pump such as Mortal's Ardor) from P0's hand
/// at `target` and resolves everything it triggers.
fn pump_target(s: &GameState, target: ObjectId) -> GameState {
    settle(&cast_pool(s, &MORTALS_ARDOR, vec![obj(target)]))
}

// ----- Acolyte's Reward -----

#[test]
fn acolytes_reward_prevents_x_damage_and_deals_it_to_any_target() {
    // Devotion to white: Skyguard {1}{W} and Skirmisher {2}{W}.
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_SKYGUARD, ELITE_SKIRMISHER, BEAR_CUB])
        .hand(P0, &[ACOLYTES_REWARD, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &ACOLYTES_REWARD,
        vec![obj(bear), Target::Player(P1)],
    ));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(bear)]));
    // 3 damage, 2 prevented: 1 marked, and 2 dealt to the opponent.
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn acolytes_reward_with_no_devotion_prevents_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ACOLYTES_REWARD, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &ACOLYTES_REWARD,
        vec![obj(bear), Target::Player(P1)],
    ));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "3 damage");
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn acolytes_reward_shield_is_used_up_and_the_amount_is_fixed() {
    // Devotion 3 (each of the three permanents has one {W}): the shield
    // prevents the next three damage only.
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_SKYGUARD, ELITE_SKIRMISHER, GREAT_HART])
        .hand(P0, &[ACOLYTES_REWARD, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let hart = bf(&s, P0, &GREAT_HART);
    let s = settle(&cast_pool(
        &s,
        &ACOLYTES_REWARD,
        vec![obj(hart), Target::Player(P1)],
    ));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(hart)]));
    assert_eq!(life(&s, P1), 17);
    assert_eq!(s.object(hart).unwrap().damage, 0);
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(hart)]));
    assert_eq!(s.object(hart).unwrap().damage, 3, "the shield is gone");
    assert_eq!(life(&s, P1), 17);
}

// ----- Akroan Phalanx -----

#[test]
fn akroan_phalanx_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_PHALANX, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ph = bf(&s, P0, &AKROAN_PHALANX);
    let mine = ids_named(&s, P0, "Bear Cub")[0];
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(ph, Keyword::Vigilance));
    let i = ability_index(&s, ph, "+1/+0");
    let s = resolve_top(&activate(&s, P0, ph, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(ph), Some(4));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn akroan_phalanx_needs_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_PHALANX])
        .mana(P0, ManaType::White, 3)
        .build();
    let ph = bf(&s, P0, &AKROAN_PHALANX);
    let i = ability_index(&s, ph, "+1/+0");
    assert!(activate(&s, P0, ph, i, vec![], Payment::from_pool()).is_err());
}

// ----- Akroan Skyguard -----

#[test]
fn akroan_skyguard_grows_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_SKYGUARD])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let sk = bf(&s, P0, &AKROAN_SKYGUARD);
    assert!(s.has_keyword(sk, Keyword::Flying));
    let s = pump_target(&s, sk);
    assert_eq!(plus_counters(&s, sk), 1);
    assert_eq!(s.power(sk), Some(1 + 1 + 1));
}

#[test]
fn akroan_skyguard_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROAN_SKYGUARD, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let sk = bf(&s, P0, &AKROAN_SKYGUARD);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = pump_target(&s, b);
    assert_eq!(plus_counters(&s, sk), 0);
}

// ----- Archetype of Courage -----

#[test]
fn archetype_of_courage_gives_first_strike_to_yours_and_takes_it_from_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_COURAGE, BEAR_CUB])
        .battlefield(P1, &[AKROAN_SERGEANT, BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let arch = bf(&s, P0, &ARCHETYPE_OF_COURAGE);
    let sergeant = bf(&s, P1, &AKROAN_SERGEANT);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(mine, Keyword::FirstStrike));
    assert!(s.has_keyword(arch, Keyword::FirstStrike), "itself too");
    assert!(!s.has_keyword(sergeant, Keyword::FirstStrike), "lost it");
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
}

#[test]
fn archetype_of_courage_without_it_the_opponent_keeps_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AKROAN_SERGEANT])
        .build();
    let sergeant = bf(&s, P1, &AKROAN_SERGEANT);
    let mine = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(sergeant, Keyword::FirstStrike));
    assert!(!s.has_keyword(mine, Keyword::FirstStrike));
}

#[test]
fn archetype_of_courage_stops_opponents_gaining_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHETYPE_OF_COURAGE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[ABANDON_REASON])
        .active_player(P1)
        .mana(P1, ManaType::Red, 3)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let spell = s.find_in_hand(P1, &ABANDON_REASON).unwrap();
    let s = settle(&cast_from(&s, P1, spell, vec![obj(theirs)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(theirs), Some(3), "the rest of the spell applies");
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
}

// ----- Dawn to Dusk -----

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    t: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(t)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn dawn_to_dusk_returns_an_enchantment_card() {
    let s = Scenario::new()
        .graveyard(P0, &[PACIFISM])
        .hand(P0, &[DAWN_TO_DUSK])
        .mana(P0, ManaType::White, 4)
        .build();
    let gy = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let s = settle(&cast_modes(&s, &DAWN_TO_DUSK, vec![0], vec![obj(gy)]).unwrap());
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
}

#[test]
fn dawn_to_dusk_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .hand(P0, &[DAWN_TO_DUSK])
        .mana(P0, ManaType::White, 4)
        .build();
    let aura = bf(&s, P1, &PACIFISM);
    let s = settle(&cast_modes(&s, &DAWN_TO_DUSK, vec![1], vec![obj(aura)]).unwrap());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
}

#[test]
fn dawn_to_dusk_does_both_in_order() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .graveyard(P0, &[BOW_OF_NYLEA])
        .hand(P0, &[DAWN_TO_DUSK])
        .mana(P0, ManaType::White, 4)
        .build();
    let aura = bf(&s, P1, &PACIFISM);
    let gy = s.find_in_graveyard(P0, &BOW_OF_NYLEA).unwrap();
    let s = settle(&cast_modes(&s, &DAWN_TO_DUSK, vec![0, 1], vec![obj(gy), obj(aura)]).unwrap());
    assert!(s.find_in_hand(P0, &BOW_OF_NYLEA).is_some());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
}

#[test]
fn dawn_to_dusk_refuses_a_non_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DAWN_TO_DUSK])
        .mana(P0, ManaType::White, 4)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    assert!(cast_modes(&s, &DAWN_TO_DUSK, vec![1], vec![obj(b)]).is_err());
    assert!(
        cast_modes(&s, &DAWN_TO_DUSK, vec![], vec![]).is_err(),
        "a mode"
    );
}

// Ruling: an illegal target isn't affected, the other mode still happens.
#[test]
fn dawn_to_dusk_with_one_illegal_target_still_does_the_other_mode() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .graveyard(P0, &[BOW_OF_NYLEA])
        .hand(P0, &[DAWN_TO_DUSK, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let aura = bf(&s, P1, &PACIFISM);
    let gy = s.find_in_graveyard(P0, &BOW_OF_NYLEA).unwrap();
    let s = cast_modes(&s, &DAWN_TO_DUSK, vec![0, 1], vec![obj(gy), obj(aura)]).unwrap();
    let dis = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let s = cast_from(&s, P0, dis, vec![obj(aura)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &BOW_OF_NYLEA).is_some());
}

// ----- Elite Skirmisher -----

#[test]
fn elite_skirmisher_may_tap_a_creature_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_SKIRMISHER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let sk = bf(&s, P0, &ELITE_SKIRMISHER);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(sk)]);
    let s = targets(&s, vec![obj(theirs)]);
    let s = resolve_top(&s);
    // "You may": say yes.
    let s = settle(&option(&s, P0, 1));
    assert!(s.object(theirs).unwrap().tapped);
}

#[test]
fn elite_skirmisher_may_decline_to_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_SKIRMISHER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let sk = bf(&s, P0, &ELITE_SKIRMISHER);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(sk)]);
    let s = targets(&s, vec![obj(theirs)]);
    let s = resolve_top(&s);
    let s = settle(&option(&s, P0, 0));
    assert!(!s.object(theirs).unwrap().tapped);
    assert_eq!(s.power(sk), Some(3 + 1), "the spell still resolves");
}

#[test]
fn elite_skirmisher_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[ELITE_SKIRMISHER, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(b)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

// ----- Ephara's Radiance -----

#[test]
fn epharas_radiance_gives_the_creature_a_life_gain_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EPHARAS_RADIANCE, P0, &BEAR_CUB)
        .mana(P0, ManaType::White, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 23);
    assert!(s.object(b).unwrap().tapped);
}

#[test]
fn epharas_radiance_needs_the_mana_and_the_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &EPHARAS_RADIANCE, P0, &BEAR_CUB)
        .mana(P0, ManaType::Green, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "gain 3 life");
    assert!(activate(&s, P0, b, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn epharas_radiance_gives_nothing_to_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GREAT_HART])
        .attached(P0, &EPHARAS_RADIANCE, P0, &BEAR_CUB)
        .build();
    let hart = bf(&s, P0, &GREAT_HART);
    assert!(
        !s.abilities_of(hart)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

// ----- Excoriate -----

#[test]
fn excoriate_exiles_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[EXCORIATE])
        .mana(P0, ManaType::White, 4)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXCORIATE, vec![obj(b)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn excoriate_refuses_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXCORIATE])
        .mana(P0, ManaType::White, 4)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &EXCORIATE, vec![obj(b)], Payment::from_pool()).is_err());
}

// ----- Fated Retribution -----

#[test]
fn fated_retribution_destroys_creatures_and_planeswalkers_and_scries_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, AJANI_VALIANT_PROTECTOR, FOREST])
        .battlefield(P1, &[BEAR_CUB, AJANI_VALIANT_PROTECTOR])
        .hand(P0, &[FATED_RETRIBUTION])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast_pool(&s, &FATED_RETRIBUTION, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.find_on_battlefield(P0, &AJANI_VALIANT_PROTECTOR)
            .is_none()
    );
    assert!(
        s.find_on_battlefield(P1, &AJANI_VALIANT_PROTECTOR)
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn fated_retribution_doesnt_scry_on_an_opponents_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FATED_RETRIBUTION])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .active_player(P1)
        .mana(P0, ManaType::White, 7)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_pool(&s, &FATED_RETRIBUTION, vec![]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.pending.is_none(), "no scry");
}

// ----- Glimpse the Sun God -----

#[test]
fn glimpse_the_sun_god_taps_x_creatures_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, GREAT_HART])
        .hand(P0, &[GLIMPSE_THE_SUN_GOD])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let a = bf(&s, P1, &BEAR_CUB);
    let b = bf(&s, P1, &GREAT_HART);
    let s = cast_x(
        &s,
        P0,
        &GLIMPSE_THE_SUN_GOD,
        vec![obj(a), obj(b)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(a).unwrap().tapped);
    assert!(s.object(b).unwrap().tapped);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn glimpse_the_sun_god_with_x_zero_only_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLIMPSE_THE_SUN_GOD])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let a = bf(&s, P1, &BEAR_CUB);
    let s = cast_x(
        &s,
        P0,
        &GLIMPSE_THE_SUN_GOD,
        vec![],
        0,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(!s.object(a).unwrap().tapped);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn glimpse_the_sun_god_needs_exactly_x_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, GREAT_HART])
        .hand(P0, &[GLIMPSE_THE_SUN_GOD])
        .mana(P0, ManaType::White, 3)
        .build();
    let a = bf(&s, P1, &BEAR_CUB);
    let card = s.find_in_hand(P0, &GLIMPSE_THE_SUN_GOD).unwrap();
    let one_for_two = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![obj(a)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(one_for_two.is_err());
}

// ----- God-Favored General -----

#[test]
fn god_favored_general_makes_two_soldiers_when_you_pay() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GOD_FAVORED_GENERAL])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let g = bf(&s, P0, &GOD_FAVORED_GENERAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_SURGE,
        vec![obj(g)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s
    } else {
        resolve_top(&s)
    };
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let soldiers = ids_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for id in soldiers {
        let ch = s.characteristics(id).unwrap();
        assert!(ch.has_type(CardType::Enchantment));
        assert!(s.is_creature(id));
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
    }
}

#[test]
fn god_favored_general_declined_payment_makes_nothing() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GOD_FAVORED_GENERAL])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let g = bf(&s, P0, &GOD_FAVORED_GENERAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_SURGE,
        vec![obj(g)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s
    } else {
        resolve_top(&s)
    };
    let s = pay(&s, P0, None);
    assert!(ids_named(&s, P0, "Soldier Token").is_empty());
}

#[test]
fn god_favored_general_doesnt_trigger_when_already_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GOD_FAVORED_GENERAL])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &GOD_FAVORED_GENERAL);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(g)]));
    assert!(s.pending.is_none());
    assert!(ids_named(&s, P0, "Soldier Token").is_empty());
}

// ----- Great Hart -----

#[test]
fn great_hart_is_a_two_four() {
    let (s, id) = cast_creature(&GREAT_HART, "{3}{W}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(4)));
}

// ----- Griffin Dreamfinder -----

#[test]
fn griffin_dreamfinder_returns_an_enchantment_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[GRIFFIN_DREAMFINDER])
            .graveyard(P0, &[PACIFISM, BEAR_CUB]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let pac = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let s = resolve_top(&cast_pool(&s, &GRIFFIN_DREAMFINDER, vec![]));
    let s = targets(&s, vec![obj(pac)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let g = bf(&s, P0, &GRIFFIN_DREAMFINDER);
    assert!(s.has_keyword(g, Keyword::Flying));
}

#[test]
fn griffin_dreamfinder_cant_take_a_non_enchantment_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[GRIFFIN_DREAMFINDER])
            .graveyard(P0, &[BEAR_CUB]),
        P0,
        "{3}{W}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &GRIFFIN_DREAMFINDER, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIFFIN_DREAMFINDER).is_some());
    assert!(
        s.pending.is_none(),
        "no legal target: the trigger is removed"
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

// ----- Hero of Iroas -----

#[test]
fn hero_of_iroas_makes_aura_spells_cost_one_less() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_IROAS, BEAR_CUB])
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 1)
        .build();
    let b = ids_named(&s, P0, "Bear Cub")[0];
    let s = cast_pool(&s, &PACIFISM, vec![obj(b)]);
    assert_eq!(s.stack.len(), 1, "paid {{W}} for {{1}}{{W}}");
}

#[test]
fn aura_spells_cost_full_without_hero_of_iroas() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(try_cast(&s, P0, &PACIFISM, vec![obj(b)], Payment::from_pool()).is_err());
}

#[test]
fn hero_of_iroas_doesnt_reduce_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_IROAS])
        .hand(P0, &[EXCORIATE])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(try_cast(&s, P0, &EXCORIATE, vec![], Payment::from_pool()).is_err());
}

// Ruling: it applies when a card is cast for its bestow cost.
#[test]
fn hero_of_iroas_reduces_a_bestow_cast() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[HERO_OF_IROAS])
            .hand(P0, &[BOON_SATYR]),
        P0,
        "{2}{G}{G}",
    )
    .build();
    let hero = bf(&s, P0, &HERO_OF_IROAS);
    // The bestowed spell targets the Hero, whose heroic trigger resolves
    // first.
    let s = settle(&cast_bestowed(&s, P0, &BOON_SATYR, hero));
    let sat = bf(&s, P0, &BOON_SATYR);
    assert_eq!(s.object(sat).unwrap().attached_to, Some(hero));
    assert_eq!(plus_counters(&s, hero), 1);
}

#[test]
fn hero_of_iroas_grows_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[HERO_OF_IROAS])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let h = bf(&s, P0, &HERO_OF_IROAS);
    let s = pump_target(&s, h);
    assert_eq!(plus_counters(&s, h), 1);
}

// ----- Hold at Bay -----

#[test]
fn hold_at_bay_prevents_the_next_seven_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(
            P0,
            &[HOLD_AT_BAY, LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &HOLD_AT_BAY, vec![obj(b)]));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(b)]));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(b)]));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "6 prevented"
    );
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![obj(b)]));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_none(),
        "1 prevented"
    );
}

#[test]
fn hold_at_bay_protects_a_player() {
    let s = Scenario::new()
        .hand(P0, &[HOLD_AT_BAY])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast_pool(&s, &HOLD_AT_BAY, vec![Target::Player(P0)]));
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s =
        settle(&cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 20);
}

// ----- Mortal's Ardor -----

#[test]
fn mortals_ardor_pumps_and_gives_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = pump_target(&s, b);
    assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(3)));
    assert!(s.has_keyword(b, Keyword::Lifelink));
    let s = hit_unblocked(&s, b);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 23);
}

// ----- Oreskos Sun Guide -----

#[test]
fn oreskos_sun_guide_gains_two_when_untapped() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[ORESKOS_SUN_GUIDE])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &ORESKOS_SUN_GUIDE);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(g)]));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn oreskos_sun_guide_doesnt_trigger_when_it_enters_or_is_already_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ORESKOS_SUN_GUIDE])
        .hand(P0, &[SAVAGE_SURGE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let g = bf(&s, P0, &ORESKOS_SUN_GUIDE);
    let s = settle(&cast_pool(&s, &SAVAGE_SURGE, vec![obj(g)]));
    assert_eq!(life(&s, P0), 20);
    let (s, _) = cast_creature(&ORESKOS_SUN_GUIDE, "{1}{W}");
    assert_eq!(life(&s, P0), 20);
}

// ----- Ornitharch -----

fn cast_ornitharch() -> GameState {
    let s = pool_for(
        Scenario::new().hand(P0, &[ORNITHARCH]).hand(P1, &[MURDER]),
        P0,
        "{3}{W}{W}",
    )
    .mana(P1, ManaType::Black, 3)
    .build();
    resolve_top(&cast(&s, P0, &ORNITHARCH, vec![], Payment::from_pool()))
}

#[test]
fn ornitharch_with_tribute_paid_is_a_five_five_and_makes_no_birds() {
    let s = cast_ornitharch();
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            player: P1,
            kind: EnterChoiceKind::Tribute(2),
            ..
        })
    ));
    let s = option(&s, P1, 1);
    let s = settle(&s);
    let o = bf(&s, P0, &ORNITHARCH);
    assert_eq!(plus_counters(&s, o), 2);
    assert_eq!((s.power(o), s.toughness(o)), (Some(5), Some(5)));
    assert!(ids_named(&s, P0, "Bird Token").is_empty());
}

#[test]
fn ornitharch_with_tribute_unpaid_makes_two_flying_birds() {
    let s = cast_ornitharch();
    let s = option(&s, P1, 0);
    let s = settle(&s);
    let o = bf(&s, P0, &ORNITHARCH);
    assert_eq!((s.power(o), s.toughness(o)), (Some(3), Some(3)));
    let birds = ids_named(&s, P0, "Bird Token");
    assert_eq!(birds.len(), 2);
    for b in birds {
        assert!(s.has_keyword(b, Keyword::Flying));
        assert_eq!((s.power(b), s.toughness(b)), (Some(1), Some(1)));
    }
}

// Ruling: the triggered ability resolves even if Ornitharch left.
#[test]
fn ornitharch_trigger_resolves_after_it_left_the_battlefield() {
    let s = cast_ornitharch();
    let s = option(&s, P1, 0);
    let o = bf(&s, P0, &ORNITHARCH);
    // P0 holds priority with the trigger on the stack; P1 kills it in response.
    let s = act(&s, GameAction::pass(P0));
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = cast_from(&s, P1, murder, vec![obj(o)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ORNITHARCH).is_none());
    assert_eq!(ids_named(&s, P0, "Bird Token").len(), 2);
}

// ----- Plea for Guidance -----

#[test]
fn plea_for_guidance_finds_up_to_two_enchantments() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[PLEA_FOR_GUIDANCE])
            .library(P0, &[FOREST, PACIFISM, BEAR_CUB, BOW_OF_NYLEA, PACIFISM]),
        P0,
        "{5}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &PLEA_FOR_GUIDANCE, vec![]));
    let a = find_in_library(&s, P0, &PACIFISM).unwrap();
    let b = find_in_library(&s, P0, &BOW_OF_NYLEA).unwrap();
    let s = choose(&s, P0, vec![a, b]);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert!(s.find_in_hand(P0, &BOW_OF_NYLEA).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn plea_for_guidance_may_find_fewer_and_refuses_other_cards() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[PLEA_FOR_GUIDANCE])
            .library(P0, &[FOREST, PACIFISM, BEAR_CUB]),
        P0,
        "{5}{W}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &PLEA_FOR_GUIDANCE, vec![]));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not an enchantment"
    );
    let pac = find_in_library(&s, P0, &PACIFISM).unwrap();
    let s = choose(&s, P0, vec![pac]);
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Silent Sentinel -----

#[test]
fn silent_sentinel_returns_an_enchantment_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SENTINEL])
        .graveyard(P0, &[BOW_OF_NYLEA])
        .build();
    let sen = bf(&s, P0, &SILENT_SENTINEL);
    let bow = s.find_in_graveyard(P0, &BOW_OF_NYLEA).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[sen], P1);
    let s = targets(&s, vec![obj(bow)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &BOW_OF_NYLEA).is_some());
}

#[test]
fn silent_sentinel_may_leave_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SENTINEL])
        .graveyard(P0, &[BOW_OF_NYLEA])
        .build();
    let sen = bf(&s, P0, &SILENT_SENTINEL);
    let bow = s.find_in_graveyard(P0, &BOW_OF_NYLEA).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[sen], P1);
    let s = targets(&s, vec![obj(bow)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &BOW_OF_NYLEA).is_some());
}

#[test]
fn silent_sentinel_needs_an_enchantment_card_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SENTINEL])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[PACIFISM])
        .build();
    let sen = bf(&s, P0, &SILENT_SENTINEL);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[sen], P1);
    assert!(
        !matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "no legal target"
    );
}

// Ruling: an Aura returned this way enters attached to something chosen as
// it enters (it doesn't target).
#[test]
fn silent_sentinel_returns_an_aura_attached_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_SENTINEL])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[PACIFISM])
        .build();
    let sen = bf(&s, P0, &SILENT_SENTINEL);
    let pac = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[sen], P1);
    let s = targets(&s, vec![obj(pac)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        // Choose what it enchants as it enters.
        choose(&s, P0, vec![bear])
    } else {
        s
    };
    let aura = bf(&s, P0, &PACIFISM);
    assert!(
        s.object(aura).unwrap().attached_to.is_some(),
        "an Aura on the battlefield is attached to something"
    );
}

// ----- Sunbond -----

#[test]
fn sunbond_puts_that_many_counters_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BOW_OF_NYLEA])
        .attached(P0, &SUNBOND, P0, &BEAR_CUB)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P0, &BOW_OF_NYLEA);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, bow, "Choose one");
    let s = apply(
        &s,
        GameAction::activate(P0, bow, i)
            .payment(Payment::from_pool())
            .mode(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(life(&s, P0), 23);
    assert_eq!(plus_counters(&s, bear), 3);
}

#[test]
fn sunbond_ignores_the_opponents_life_gain_and_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GREAT_HART])
        .battlefield(P1, &[BOW_OF_NYLEA])
        .attached(P0, &SUNBOND, P0, &BEAR_CUB)
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let bow = bf(&s, P1, &BOW_OF_NYLEA);
    let bear = bf(&s, P0, &BEAR_CUB);
    let hart = bf(&s, P0, &GREAT_HART);
    let i = ability_index(&s, bow, "Choose one");
    let s = apply(
        &s,
        GameAction::activate(P1, bow, i)
            .payment(Payment::from_pool())
            .mode(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(life(&s, P1), 23);
    assert_eq!(plus_counters(&s, bear), 0);
    assert_eq!(plus_counters(&s, hart), 0);
}

// ----- Vanguard of Brimaz -----

#[test]
fn vanguard_of_brimaz_makes_a_cat_soldier_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[VANGUARD_OF_BRIMAZ])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let v = bf(&s, P0, &VANGUARD_OF_BRIMAZ);
    assert!(s.has_keyword(v, Keyword::Vigilance));
    let s = pump_target(&s, v);
    let cats = ids_named(&s, P0, "Cat Soldier Token");
    assert_eq!(cats.len(), 1);
    assert!(s.has_keyword(cats[0], Keyword::Vigilance));
    assert_eq!((s.power(cats[0]), s.toughness(cats[0])), (Some(1), Some(1)));
}

#[test]
fn vanguard_of_brimaz_ignores_spells_that_target_others() {
    let s = Scenario::new()
        .battlefield(P0, &[VANGUARD_OF_BRIMAZ, BEAR_CUB])
        .hand(P0, &[MORTALS_ARDOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = pump_target(&s, b);
    assert!(ids_named(&s, P0, "Cat Soldier Token").is_empty());
}
