//! Behaviour tests for the blue Oath of the Gatewatch (OGW) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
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

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

#[test]
fn cyclone_sire_animates_a_land_when_it_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[CYCLONE_SIRE, FOREST])
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2)
            .active_player(P1)
            .build()
    };
    // Bolt (3) doesn't kill a 3/4: use two.
    let s = build();
    let sire = bf(&s, P0, &CYCLONE_SIRE);
    let forest = bf(&s, P0, &FOREST);
    let mut s = s;
    s.priority = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(sire)],
        Payment::from_pool(),
    ));
    let mut s = s;
    s.priority = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(sire)],
        Payment::from_pool(),
    ));
    let s = if let Some(Decision::TriggerTargets { .. }) = s.pending {
        choose_targets(&s, P0, vec![obj(forest)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.characteristics(forest).unwrap().has_subtype("Elemental"));
}

#[test]
fn gift_of_tusks_makes_a_vanilla_green_elephant() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUD_MANTA])
        .hand(P0, &[GIFT_OF_TUSKS])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let manta = bf(&s, P1, &CLOUD_MANTA);
    let s = settle(&cast_pool(&s, &GIFT_OF_TUSKS, vec![obj(manta)]));
    assert_eq!((s.power(manta), s.toughness(manta)), (Some(3), Some(3)));
    assert!(!s.has_keyword(manta, Keyword::Flying));
    let c = s.characteristics(manta).unwrap();
    assert!(c.has_subtype("Elephant") && !c.has_subtype("Fish"));
    assert_eq!(c.colors, vec![Color::Green]);
    // It wears off at end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.has_keyword(manta, Keyword::Flying));
}

#[test]
fn hedron_alignment_wins_only_with_all_four_zones() {
    let build = |exile: bool| {
        let mut sc = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[HEDRON_ALIGNMENT])
            .hand(P0, &[HEDRON_ALIGNMENT])
            .graveyard(P0, &[HEDRON_ALIGNMENT])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        if exile {
            sc = sc.exile(P0, &[HEDRON_ALIGNMENT]);
        }
        sc.build()
    };
    let to_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    let s = resolve_top(&to_upkeep(&build(true)));
    let s = option(&s, P0, 1);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    // Declining the reveal: no win.
    let s = resolve_top(&to_upkeep(&build(true)));
    let s = option(&s, P0, 0);
    assert_eq!(s.status, GameStatus::InProgress);
    // One zone short.
    let s = resolve_top(&to_upkeep(&build(false)));
    let s = option(&s, P0, 1);
    assert_eq!(s.status, GameStatus::InProgress);
}

#[test]
fn hedron_alignment_has_hexproof_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_ALIGNMENT])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .build();
    let h = bf(&s, P0, &HEDRON_ALIGNMENT);
    assert!(s.has_keyword(h, Keyword::Hexproof));
    let i = ability_index(&s, h, "Scry 1");
    let s = resolve_top(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

#[test]
fn oath_of_jace_draws_three_discards_two_and_scries_per_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_JACE])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast_pool(&s, &OATH_OF_JACE, vec![]));
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 3);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    assert_eq!(hand_size(&s, P0), 1);
    // Upkeep: scry X for X planeswalkers.
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(
            P0,
            &[OATH_OF_JACE, GIDEON_ALLY_OF_ZENDIKAR, OB_NIXILIS_REIGNITED],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry, got {other:?}"),
    }
}

#[test]
fn roiling_waters_bounces_up_to_two_and_a_player_draws_two() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ROILING_WATERS])
        .mana(P0, ManaType::Blue, 7)
        .unknown_library(P0, 10)
        .build();
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = settle(&cast_pool(
        &s,
        &ROILING_WATERS,
        vec![obj(theirs[0]), obj(theirs[1]), Target::Player(P0)],
    ));
    assert_eq!(hand_size(&s, P1), 2);
    assert_eq!(hand_size(&s, P0), 2);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "yours stays"
    );
    // Your own creature isn't a legal target.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ROILING_WATERS])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &ROILING_WATERS,
            vec![obj(mine), Target::Unchosen, Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn sweep_away_bounces_and_an_attacker_may_go_on_top_of_the_library() {
    // Not attacking: back to the hand, no choice.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SWEEP_AWAY])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SWEEP_AWAY, vec![obj(cub)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    // Attacking: either.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[SWEEP_AWAY])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = advance_until(&attack(&s, P0, &[cub], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let mut s = s;
    s.pending = None;
    s.priority = Some(P1);
    let top = settle(&cast(
        &s,
        P1,
        &SWEEP_AWAY,
        vec![obj(cub)],
        Payment::tap(&lands),
    ));
    let top = option(&top, P1, 1);
    assert!(top.find_in_hand(P0, &BEAR_CUB).is_none());
    assert_eq!(top.player(P0).library.len(), 1);
}

#[test]
fn umara_entangler_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[UMARA_ENTANGLER])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let u = bf(&s, P0, &UMARA_ENTANGLER);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(u)]);
    let s = settle(&s);
    // +3/+3 from the spell, +1/+1 from prowess.
    assert_eq!(s.power(u), Some(2 + 3 + 1));
}

// ----- Rulings -----

/// Ruling: Gift of Tusks keeps other card types, and effects applying
/// later (Giant Growth) still add on top of the 3/3.
#[test]
fn gift_of_tusks_later_pumps_apply() {
    let s = Scenario::new()
        .battlefield(P1, &[KOR_SKY_CLIMBER])
        .hand(P0, &[GIFT_OF_TUSKS, GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let k = bf(&s, P1, &KOR_SKY_CLIMBER);
    let s = settle(&cast_pool(&s, &GIFT_OF_TUSKS, vec![obj(k)]));
    assert_eq!((s.power(k), s.toughness(k)), (Some(3), Some(3)));
    assert!(
        s.characteristics(k)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(k)]));
    assert_eq!((s.power(k), s.toughness(k)), (Some(6), Some(6)));
}

/// Ruling: with no planeswalkers, Oath of Jace's upkeep trigger doesn't
/// scry.
#[test]
fn oath_of_jace_with_no_planeswalkers_doesnt_scry() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[OATH_OF_JACE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
}

/// Ruling: a land that's already a creature gets base 0/0 again and keeps
/// the counters it had.
#[test]
fn cyclone_sire_on_a_land_with_counters_keeps_them() {
    let s = Scenario::new()
        .battlefield(P0, &[CYCLONE_SIRE, FOREST])
        .counters(P0, &FOREST, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let sire = bf(&s, P0, &CYCLONE_SIRE);
    let forest = bf(&s, P0, &FOREST);
    let mut s = s;
    for _ in 0..2 {
        s.priority = Some(P1);
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(sire)],
            Payment::from_pool(),
        ));
    }
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(5), Some(5)));
}

/// The payment for a spell cast for its surge cost (its printed
/// alternative cost, rule 702.117a), from the mana pool.
fn surge_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// P0 casts Lightning Bolt at P1 and it resolves: a spell cast this turn.
fn after_a_bolt(s: &GameState) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// Comparative Analysis: no surge without another spell; after one, {2}{U}.
#[test]
fn comparative_analysis_surges() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, COMPARATIVE_ANALYSIS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &COMPARATIVE_ANALYSIS,
            vec![Target::Player(P0)],
            surge_cost()
        )
        .is_err()
    );
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMPARATIVE_ANALYSIS,
        vec![Target::Player(P0)],
        surge_cost(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Containment Membrane: surged for {U}; enchanted creature doesn't untap.
#[test]
fn containment_membrane_keeps_it_tapped() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CONTAINMENT_MEMBRANE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTAINMENT_MEMBRANE,
        vec![Target::Object(bears)],
        surge_cost(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped);
}

/// Crush of Tentacles: every nonland permanent returns; surged, an 8/8
/// Octopus too.
#[test]
fn crush_of_tentacles_makes_an_octopus_when_surged() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CRUSH_OF_TENTACLES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 5)
        .battlefield(P0, &[ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(&s, P0, &CRUSH_OF_TENTACLES, vec![], surge_cost()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let octopus: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Octopus Token")
        .collect();
    assert_eq!(octopus.len(), 1);
    assert_eq!(s.power(octopus[0]), Some(8));
}

/// Grip of the Roil: tap, freeze, draw.
#[test]
fn grip_of_the_roil_taps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GRIP_OF_THE_ROIL])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIP_OF_THE_ROIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Jwar Isle Avenger: surged for {2}{U}; flying.
#[test]
fn jwar_isle_avenger_surges() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, JWAR_ISLE_AVENGER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(&s, P0, &JWAR_ISLE_AVENGER, vec![], surge_cost()));
    let id = s.find_on_battlefield(P0, &JWAR_ISLE_AVENGER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Overwhelming Denial: surged for {U}{U}, counter target spell.
#[test]
fn overwhelming_denial_counters_when_surged() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, OVERWHELMING_DENIAL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mtg_engine::stack::StackSource::Spell(bolt) = s.stack[0].source else {
        panic!("a spell")
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMING_DENIAL,
        vec![Target::Object(bolt)],
        surge_cost(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Unity of Purpose: support 2, then untap each creature you control with
/// a +1/+1 counter.
#[test]
fn unity_of_purpose_supports_and_untaps() {
    let mut s = Scenario::new()
        .hand(P0, &[UNITY_OF_PURPOSE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    s.object_mut(bears).unwrap().tapped = true;
    s.object_mut(lions).unwrap().tapped = true;
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNITY_OF_PURPOSE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
}

/// Cultivator Drone: its {C} pays for a colorless spell (all of it, the
/// generic part too) but not for a colored spell without {C}.
#[test]
fn cultivator_drone_mana_pays_only_for_colorless_things() {
    let mut s = Scenario::new()
        .battlefield(P0, &[CULTIVATOR_DRONE])
        .hand(P0, &[ELDRAZI_SKYSPAWNER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let drone = s.find_on_battlefield(P0, &CULTIVATOR_DRONE).unwrap();
    // Its mana ability follows devoid.
    let drone_mana = |id| Payment {
        mana_sources: vec![ManaSource::new(id, 1, None)],
        ..Payment::from_pool()
    };
    s.object_mut(drone).unwrap().summoning_sick = false;
    // Only the Drone's {C} for the Bears' {1}: refused.
    let mut green_only = s.clone();
    green_only
        .player_mut(P0)
        .mana_pool
        .units
        .retain(|u| u.kind == ManaType::Green);
    assert!(try_cast(&green_only, P0, &GRIZZLY_BEARS, vec![], drone_mana(drone)).is_err());
    let s = cast(&s, P0, &ELDRAZI_SKYSPAWNER, vec![], drone_mana(drone));
    assert!(s.object(drone).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
}
