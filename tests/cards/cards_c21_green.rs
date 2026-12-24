//! Commander 2021 (C21): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn fractals(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == "Fractal Token" && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// Ezzaroot Channeler: creature spells cost {X} less for the life gained
/// this turn, only their generic mana (601.2f), and other spells don't.
#[test]
fn ezzaroot_channeler_cheapens_creature_spells_by_life_gained() {
    let after_gaining = |mana| {
        let s = Scenario::new()
            .battlefield(P0, &[EZZAROOT_CHANNELER])
            .hand(P0, &[GRIZZLY_BEARS, DIVINATION])
            .mana(P0, mana, 1)
            .build();
        assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
        let channeler = bf(&s, P0, &EZZAROOT_CHANNELER);
        let i = ability_index(&s, channeler, "gain 2 life");
        resolve_top(&activate(&s, P0, channeler, i, vec![], Payment::default()).unwrap())
    };
    let s = after_gaining(ManaType::Green);
    assert_eq!(s.player(P0).life, 22);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{G}} is left to pay");
    // {1}{G} less 2 doesn't touch the {G}, and {2}{U} for a sorcery is still
    // {2}{U}.
    let s = after_gaining(ManaType::Blue);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
}

/// Fractal Harness: X +1/+1 counters on the Fractal, which it's attached to,
/// doubled when it attacks.
#[test]
fn fractal_harness_makes_and_doubles_its_fractal() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[FRACTAL_HARNESS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{4}{G}",
    )
    .build();
    let s = resolve_stack(&cast_x(
        &s,
        P0,
        &FRACTAL_HARNESS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let harness = bf(&s, P0, &FRACTAL_HARNESS);
    let [fractal] = fractals(&s, P0)[..] else {
        panic!("one Fractal")
    };
    assert_eq!(pt(&s, fractal), (2, 2));
    assert_eq!(s.object(harness).unwrap().attached_to, Some(fractal));
    // Next turn it can attack.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[fractal], P1));
    assert_eq!(plus_counters(&s, fractal), 4);
}

/// Fractal Harness: with X 0 the Fractal dies, and the Equipment stays.
#[test]
fn fractal_harness_with_x_zero_leaves_no_fractal() {
    let s = pool_for(Scenario::new().hand(P0, &[FRACTAL_HARNESS]), P0, "{2}{G}").build();
    let s = resolve_stack(&cast_x(
        &s,
        P0,
        &FRACTAL_HARNESS,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(fractals(&s, P0).is_empty());
    assert_eq!(
        s.object(bf(&s, P0, &FRACTAL_HARNESS)).unwrap().attached_to,
        None
    );
}

/// Guardian Augmenter: flash; a creature that isn't a commander gets nothing.
#[test]
fn guardian_augmenter_leaves_other_creatures_alone() {
    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GUARDIAN_AUGMENTER]),
        P0,
        "{2}{G}",
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_AUGMENTER,
        vec![],
        Payment::from_pool(),
    ));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GUARDIAN_AUGMENTER)), (2, 2));
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
}

/// Paradox Zone: enters with a growth counter; each of your end steps
/// doubles them, then makes a Fractal with that many +1/+1 counters.
#[test]
fn paradox_zone_doubles_and_makes_a_fractal() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[PARADOX_ZONE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{4}{G}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &PARADOX_ZONE, vec![], Payment::from_pool()));
    let zone = bf(&s, P0, &PARADOX_ZONE);
    let growth = CounterKind::from_key("growth");
    assert_eq!(s.object(zone).unwrap().counter(&growth), 1);
    let s = through_end_step(&s);
    assert_eq!(s.object(zone).unwrap().counter(&growth), 2);
    assert_eq!(
        fractals(&s, P0)
            .iter()
            .map(|f| pt(&s, *f))
            .collect::<Vec<_>>(),
        [(2, 2)]
    );
    // Not at the opponent's end step.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    let s = through_end_step(&s);
    assert_eq!(s.object(zone).unwrap().counter(&growth), 4);
    assert_eq!(fractals(&s, P0).len(), 2);
}

/// Paradox Zone: destroyed in response, it doubles nothing, and X is the
/// number of growth counters it last had (608.2h).
#[test]
fn paradox_zone_destroyed_in_response_uses_its_last_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PARADOX_ZONE, PLAINS, FOREST])
        .counters(P0, &PARADOX_ZONE, CounterKind::from_key("growth"), 3)
        .hand(P0, &[DISENCHANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let zone = Target::Object(bf(&s, P0, &PARADOX_ZONE));
    let lands = Payment::tap(&[bf(&s, P0, &PLAINS), bf(&s, P0, &FOREST)]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&cast(&s, P0, &DISENCHANT, vec![zone], lands));
    let made: Vec<_> = fractals(&s, P0).iter().map(|f| pt(&s, *f)).collect();
    assert_eq!(made, [(3, 3)]);
}

/// Ruxa: vanilla creatures get +1/+1, an Aura or Equipment that gives an
/// ability ends it, and Ruxa has abilities itself.
#[test]
fn ruxa_pumps_creatures_with_no_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[RUXA_PATIENT_PROFESSOR, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P0, &[RUNECLAW_BEAR])
        .attached(P0, &BATTLEMAGES_BRACERS, P0, &RUNECLAW_BEAR)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &RUNECLAW_BEAR)), (2, 2), "it has haste");
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &RUXA_PATIENT_PROFESSOR)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Ruxa: entering or attacking returns a creature card with no abilities,
/// and only such a card.
#[test]
fn ruxa_returns_a_vanilla_creature_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RUXA_PATIENT_PROFESSOR])
            .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, RUNECLAW_BEAR])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{2}{G}{G}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUXA_PATIENT_PROFESSOR,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let aim = |t| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(t)],
    };
    assert!(apply(&s, aim(angel), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, aim(bears)));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // Attacking, two turns later.
    let ruxa = bf(&s, P0, &RUXA_PATIENT_PROFESSOR);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ruxa], P1);
    let cub = s.find_in_graveyard(P0, &RUNECLAW_BEAR).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &RUNECLAW_BEAR).is_some());
}

/// Ruxa: a blocked creature with no abilities may assign its damage to the
/// player as though it weren't blocked; one with abilities may not.
#[test]
fn ruxa_lets_blocked_vanilla_creatures_hit_the_player() {
    let hit = |attacker: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RUXA_PATIENT_PROFESSOR, attacker.clone()])
            .battlefield(P1, &[MEMNITE])
            .build();
        let a = bf(&s, P0, &attacker);
        let s = attack(&s, P0, &[a], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, bf(&s, P1, &MEMNITE), a);
        advance_until(&s, |s| {
            s.pending.is_some() || (s.turn.step == Step::CombatDamage && s.priority.is_some())
        })
    };
    let s = hit(GRIZZLY_BEARS);
    let Some(Decision::AssignCombatDamage { .. }) = &s.pending else {
        panic!("expected the damage assignment, got {:?}", s.pending)
    };
    let to_player = GameAction::AssignCombatDamage {
        player: P0,
        assignment: vec![DamageAssignment {
            target: Target::Player(P1),
            amount: 3,
        }],
    };
    let s = act(&s, to_player);
    assert_eq!(s.player(P1).life, 17);
    // Llanowar Elves has an ability.
    let s = hit(LLANOWAR_ELVES);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 20);
}

/// Sequence Engine: the target's mana value is X, from any graveyard; the
/// Fractal gets X counters; only as a sorcery.
#[test]
fn sequence_engine_turns_a_creature_card_into_a_fractal() {
    let build = |p| {
        Scenario::new()
            .active_player(p)
            .battlefield(P0, &[SEQUENCE_ENGINE])
            .graveyard(P1, &[GRIZZLY_BEARS, DIVINATION])
            .graveyard(P0, &[SERRA_ANGEL])
            .mana(P0, ManaType::Colorless, 5)
            .build()
    };
    let s = build(P0);
    let engine = bf(&s, P0, &SEQUENCE_ENGINE);
    let i = ability_index(&s, engine, "Fractal");
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let go = |s: &GameState, t: ObjectId, x| {
        activate_x(
            s,
            P0,
            engine,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
            x,
        )
    };
    assert!(go(&s, bears, 3).is_err(), "mana value 2, not 3");
    assert!(go(&s, s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap(), 2).is_err());
    let after = resolve_top(&go(&s, bears, 2).unwrap());
    exiled(&after, &GRIZZLY_BEARS);
    assert_eq!(pt(&after, fractals(&after, P0)[0]), (2, 2));
    // Not on the opponent's turn.
    let s = act(&build(P1), GameAction::pass(P1));
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(go(&s, bears, 2).is_err());
}

fn trudge_scenario() -> Scenario {
    Scenario::new()
        .hand(P0, &[ANGELS_MERCY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

/// Sproutback Trudge: from hand it costs {X} less for the 7 life gained,
/// never less than {G}{G}.
#[test]
fn sproutback_trudge_costs_less_for_life_gained() {
    let s = trudge_scenario()
        .hand(P0, &[SPROUTBACK_TRUDGE, ANGELS_MERCY])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 34);
    let forests = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect::<Vec<_>>();
    // 14 life gained, {7}{G}{G}: {G}{G} is still paid.
    assert!(try_cast(&s, P0, &SPROUTBACK_TRUDGE, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPROUTBACK_TRUDGE,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &SPROUTBACK_TRUDGE)), (9, 7));
}

/// Sproutback Trudge: at your end step, if you gained life this turn, it may
/// be cast from the graveyard, paying its cost.
#[test]
fn sproutback_trudge_is_cast_from_the_graveyard_at_end_step() {
    let s = trudge_scenario()
        .graveyard(P0, &[SPROUTBACK_TRUDGE])
        .build();
    let none = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(none.stack.is_empty(), "no life gained this turn");
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority.is_some()
    }));
    let trudge = s.find_in_graveyard(P0, &SPROUTBACK_TRUDGE).unwrap();
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &SPROUTBACK_TRUDGE).is_some());
    assert!(
        cast_from(&s, P0, trudge, vec![], free()).is_err(),
        "not free"
    );
    let forests = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = cast_from(&s, P0, trudge, vec![], Payment::tap(&forests[..2])).unwrap();
    let s = resolve_stack(&s);
    bf(&s, P0, &SPROUTBACK_TRUDGE);
}

/// Trudge Garden: once for each life-gaining event, {2} for one 4/4 trampler,
/// or nothing.
#[test]
fn trudge_garden_pays_two_for_a_fungus_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUDGE_GARDEN])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "one event of 7 life");
    let s = resolve_top(&s);
    let beasts = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Fungus Beast Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert!(beasts(&pay(&s, P0, None)).is_empty());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let [beast] = beasts(&s)[..] else {
        panic!("one Fungus Beast")
    };
    assert_eq!(pt(&s, beast), (4, 4));
    assert!(s.has_keyword(beast, Keyword::Trample));
}

/// Ruxa: a land's mana ability is an ability, printed or not (rule 305.6).
#[test]
fn ruxa_leaves_a_land_creature_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[RUXA_PATIENT_PROFESSOR, DRYAD_ARBOR, GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &DRYAD_ARBOR)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
}

/// Ruling (Adrix and Nev): each of the two Fractals gets the counters; the
/// Harness is attached to one of them.
#[test]
fn fractal_harness_with_two_fractals() {
    let s = Scenario::new()
        .battlefield(P0, &[ADRIX_AND_NEV_TWINCASTERS])
        .hand(P0, &[FRACTAL_HARNESS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_x(&s, P0, &FRACTAL_HARNESS, vec![], 2, Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let made = fractals(&s, P0);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![made[1]])
    } else {
        s
    };
    assert_eq!(made.len(), 2);
    for f in &made {
        assert_eq!(plus_counters(&s, *f), 2);
    }
    let harness = bf(&s, P0, &FRACTAL_HARNESS);
    let on = s.object(harness).unwrap().attached_to.unwrap();
    assert!(made.contains(&on));
}
