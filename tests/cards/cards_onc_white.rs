//! Behaviour tests for the white cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn equipped_attacker(equipment: OracleId) -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &equipment, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 2)
        .build()
}

#[test]
fn clever_concealment_is_convoked_and_phases_out_your_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CLEVER_CONCEALMENT])
        .battlefield(P0, &[SERRA_ANGEL, SAVANNAH_LIONS, SOL_RING, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let (angel, lions) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P0, &SAVANNAH_LIONS));
    let conceal = |targets: &[ObjectId]| {
        let targets = targets.iter().map(|id| Target::Object(*id)).collect();
        let paid = Payment {
            additional: vec![AdditionalCost::Convoke(vec![angel, lions])],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &CLEVER_CONCEALMENT, targets, paid)
    };
    let ring = bf(&s, P0, &SOL_RING);
    assert!(conceal(&[bf(&s, P0, &FOREST)]).is_err());
    assert!(conceal(&[bf(&s, P1, &GRIZZLY_BEARS)]).is_err());
    assert!(conceal(&[]).is_ok());
    let s = resolve_top(&conceal(&[angel, ring]).unwrap());
    let out = |id| s.object(id).unwrap().zone == Zone::PhasedOut;
    assert!(out(angel) && out(ring) && !out(lions));
}

#[test]
fn glimmer_lens_draws_when_another_creature_attacks_too() {
    let s = equipped_attacker(GLIMMER_LENS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty(), "alone");
    assert!(attack(&s, P0, &[angel], P1).stack.is_empty());
    let s = attack(&s, P0, &[bears, angel], P1);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
}

#[test]
fn kembas_banner_arms_a_rebel_counting_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[KEMBAS_BANNER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &KEMBAS_BANNER, vec![], Payment::from_pool()));
    let rebel = s.find_on_battlefield_named(P0, "Rebel Token").unwrap();
    let banner = bf(&s, P0, &KEMBAS_BANNER);
    assert_eq!(s.object(banner).unwrap().attached_to, Some(rebel));
    assert_eq!(pt(&s, rebel), (4, 4));
}

#[test]
fn norns_choirmaster_cares_only_for_a_commander() {
    let s = Scenario::new()
        .hand(P0, &[NORNS_CHOIRMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NORNS_CHOIRMASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn norns_decree_poisons_whoever_hits_you_once() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NORNS_DECREE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[FOREST, FOREST])
        .build();
    let attackers = s.creatures_controlled_by(P1);
    let attacked = attack(&s, P1, &attackers, P0);
    assert!(attacked.stack.is_empty(), "nobody is poisoned");
    let hit = advance_until(&attacked, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(hit.player(P1).poison(), 1, "one for both creatures");
    assert_eq!(hit.player(P0).poison(), 0);
}

#[test]
fn norns_decree_rewards_attacking_a_poisoned_player() {
    for (poisoned, draws) in [(P0, 1), (P1, 0)] {
        let mut s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NORNS_DECREE])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .build();
        s.player_mut(poisoned).set_poison(1);
        let attackers = s.creatures_controlled_by(P1);
        let s = attack(&s, P1, &attackers, P0);
        assert_eq!(s.stack.len(), draws, "only if they're poisoned");
        let s = resolve_stack(&s);
        assert_eq!(s.player(P1).hand.len(), draws, "the attacking player");
        assert_eq!(s.player(P0).hand.len(), 0);
    }
}

#[test]
fn staff_of_the_storyteller_counts_creature_tokens_you_create() {
    let s = Scenario::new()
        .hand(P0, &[STAFF_OF_THE_STORYTELLER, RAISE_THE_ALARM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let story = CounterKind::Named("story".into());
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAFF_OF_THE_STORYTELLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&s);
    let staff = bf(&s, P0, &STAFF_OF_THE_STORYTELLER);
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_some());
    assert_eq!(s.object(staff).unwrap().counter(&story), 1);
    let two = cast(&s, P0, &RAISE_THE_ALARM, vec![], Payment::from_pool());
    let two = resolve_stack(&two);
    assert_eq!(two.object(staff).unwrap().counter(&story), 2, "once");
    let s = resolve_top(
        &use_ability(&two, P0, &STAFF_OF_THE_STORYTELLER, "Draw a card", vec![]).unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.object(staff).unwrap().counter(&story), 1);
}
