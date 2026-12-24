//! Limited Edition Alpha (LEA): colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The creature it gives banding attacks in a band with one without; the
/// next turn it no longer can.
#[test]
fn helm_of_chatzuk_gives_banding_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HELM_OF_CHATZUK, GRIZZLY_BEARS, CRAW_WURM])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [bears, wurm] = [&GRIZZLY_BEARS, &CRAW_WURM].map(|c| bf(&s, P0, c));
    let bands = |s: &GameState| {
        let s = to_declare_attackers(s);
        try_attack_banding(&s, P0, &[bears, wurm], &[&[bears, wurm]], P1).is_ok()
    };
    assert!(!bands(&s));
    let s = use_ability(
        &s,
        P0,
        &HELM_OF_CHATZUK,
        "banding",
        vec![Target::Object(bears)],
    );
    let s = resolve_top(&s.unwrap());
    assert!(bands(&s));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bears, Keyword::Banding));
}

/// Each upkeep after it's gone, one more of the lands it marked is cleaned,
/// a mire counter put there by something else included; each only once.
#[test]
fn cyclopean_tomb_cleans_one_land_each_upkeep() {
    let mut s = Scenario::new()
        .battlefield(P0, &[CYCLOPEAN_TOMB, FOREST, ISLAND])
        .hand(P0, &[SMASH_TO_SMITHEREENS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .step(Step::Upkeep)
        .build();
    let tomb = bf(&s, P0, &CYCLOPEAN_TOMB);
    let lands = [bf(&s, P0, &FOREST), bf(&s, P0, &ISLAND)];
    let mire = || CounterKind::Named("mire".to_string());
    let mires = |s: &GameState| lands.map(|l| s.object(l).unwrap().counters.contains_key(&mire()));
    let my_upkeep = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::Upkeep && s.priority == Some(P0)
        })
    };
    let first = s.turn.number;
    for (i, land) in lands.into_iter().enumerate() {
        s = my_upkeep(&s, first + 2 * i as u32);
        s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
        let target = vec![Target::Object(land)];
        s = resolve_top(&activate(&s, P0, tomb, 0, target, Payment::from_pool()).unwrap());
        let subtypes = s.characteristics(land).unwrap().subtypes.clone();
        assert_eq!(subtypes, vec!["Swamp".to_string()]);
    }
    s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    s = resolve_stack(&play(
        &s,
        P0,
        &SMASH_TO_SMITHEREENS,
        vec![Target::Object(tomb)],
    ));
    assert_eq!(mires(&s), [true, true]);
    s = my_upkeep(&s, first + 4);
    s = resolve_top(&s);
    s = choose(&s, P0, vec![lands[1]]);
    assert_eq!(mires(&s), [true, false]);
    assert!(
        s.characteristics(lands[1])
            .unwrap()
            .subtypes
            .contains(&"Island".to_string())
    );
    s = resolve_top(&my_upkeep(&s, first + 6));
    assert_eq!(mires(&s), [false, false]);
}

/// The mana spent on X says which creature cards may be cast (by amount and
/// types), face down; what would be done with the creature turns it up.
#[test]
fn illusionary_mask_casts_a_creature_face_down_until_it_acts() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUSIONARY_MASK])
        .battlefield(P1, &[ICY_MANIPULATOR])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mask = bf(&s, P0, &ILLUSIONARY_MASK);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let activation = GameAction::activate(P0, mask, 0).x(4);
    let s = resolve_top(&apply(&s, activation.build(), &ApplyFlags::default()).unwrap());
    // Four red mana pays the giant's {3}{R}, not {1}{G} or {3}{W}{W}.
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { choice: EffectChoice::CastIfAble { card, .. }, .. })
            if *card == giant
    ));
    let action = queries::casting::cast_action(&s, giant, false, None).expect("castable");
    let s = resolve_top(&apply(&s, action, &ApplyFlags::default()).unwrap());
    let masked = s
        .permanents()
        .find(|o| o.controller == P0 && o.face_down)
        .unwrap()
        .id;
    assert_eq!((s.power(masked), s.toughness(masked)), (Some(2), Some(2)));

    // Becoming tapped turns it up; so does being dealt damage.
    let icy = bf(&s, P1, &ICY_MANIPULATOR);
    let theirs = apply(&s, GameAction::pass(P0), &ApplyFlags::default()).unwrap();
    let theirs = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&theirs);
    let target = vec![Target::Object(masked)];
    let tapped = resolve_top(&activate(&theirs, P1, icy, 0, target, Payment::from_pool()).unwrap());
    let up = tapped.object(masked).unwrap();
    assert!(up.tapped && !up.face_down);
    let shocked = Scenario::new()
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let shocked = apply(&shocked, GameAction::pass(P0), &ApplyFlags::default()).unwrap();
    let shocked = resolve_top(&play(&shocked, P1, &SHOCK, vec![Target::Object(masked)]));
    // Dealt 2 damage as a 3/3: it lives.
    let up = shocked.object(masked).unwrap();
    assert!(!up.face_down);
    assert_eq!(up.damage, 2);
}

/// It's turned face up as it blocks and assigns its damage, not before.
#[test]
fn illusionary_mask_creature_turns_up_to_assign_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUSIONARY_MASK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mask = bf(&s, P0, &ILLUSIONARY_MASK);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let activation = GameAction::activate(P0, mask, 0).x(4);
    let s = resolve_top(&apply(&s, activation.build(), &ApplyFlags::default()).unwrap());
    let action = queries::casting::cast_action(&s, giant, false, None).expect("castable");
    let s = resolve_top(&apply(&s, action, &ApplyFlags::default()).unwrap());
    let masked = s
        .permanents()
        .find(|o| o.controller == P0 && o.face_down)
        .unwrap()
        .id;
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::DeclareAttackers
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P0, masked, bears);
    assert!(s.object(masked).unwrap().face_down);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let up = s.object(masked).unwrap();
    assert!(!up.face_down);
    assert_eq!(up.damage, 2);
    assert!(s.object(bears).is_none());
}
