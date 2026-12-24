//! Behaviour tests for the colorless Darksteel (DST) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Activates the ability `fragment` names, paid from the pool.
fn using(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Casts the copy the game offers, free.
fn cast_the_copy(s: &GameState, targets: Vec<Target>) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(s, P0, *copy, targets, free()).unwrap()
}

/// Arcbound Worker enters with a counter; as it dies the counter may go on
/// target artifact creature.
#[test]
fn arcbound_worker_moves_its_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[ARCBOUND_WORKER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &ARCBOUND_WORKER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let id = s.find_on_battlefield(P0, &ARCBOUND_WORKER).unwrap();
    assert_eq!(s.power(id), Some(1));
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    );
    let s = resolve_top(&bolt);
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(thopter)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(option(&s, P0, 0).power(thopter), Some(0));
    assert_eq!(option(&s, P0, 1).power(thopter), Some(1));
}

/// Its ruling: a -1/-1 counter kills it with its +1/+1 counter still on it,
/// so that one moves.
#[test]
fn arcbound_worker_killed_by_a_counter_still_moves_its_own() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCBOUND_WORKER, ORNITHOPTER])
        .counters(P0, &ARCBOUND_WORKER, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &ARCBOUND_WORKER, CounterKind::MinusOneMinusOne, 1)
        .build();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &ARCBOUND_WORKER).is_some());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(thopter)])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.power(thopter), Some(1));
}

/// Arcbound Overseer: each upkeep, a counter on each creature you control
/// with modular, itself included, whatever their N; not on others'.
#[test]
fn arcbound_overseer_grows_creatures_with_modular() {
    let plus = CounterKind::PlusOnePlusOne;
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .active_player(P1)
        .battlefield(P0, &[ARCBOUND_OVERSEER, ARCBOUND_WANDERER, ORNITHOPTER])
        .battlefield(P1, &[ARCBOUND_WORKER])
        .counters(P0, &ARCBOUND_OVERSEER, plus.clone(), 6)
        .counters(P0, &ARCBOUND_WANDERER, plus.clone(), 2)
        .counters(P1, &ARCBOUND_WORKER, plus, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let power = |p, card| s.power(s.find_on_battlefield(p, &card).unwrap());
    assert_eq!(power(P0, ARCBOUND_OVERSEER), Some(7));
    assert_eq!(power(P0, ARCBOUND_WANDERER), Some(3));
    assert_eq!(power(P0, ORNITHOPTER), Some(0));
    assert_eq!(power(P1, ARCBOUND_WORKER), Some(1));
}

/// Arcbound Ravager: sacrificing an artifact, itself among them, grows it;
/// sacrificing itself last, its counters move, the last one having found
/// nothing to go on.
#[test]
fn arcbound_ravager_eats_artifacts_and_passes_its_counters_on() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARCBOUND_RAVAGER, ORNITHOPTER, MOX_PEARL, GRIZZLY_BEARS],
        )
        .counters(P0, &ARCBOUND_RAVAGER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let id = s.find_on_battlefield(P0, &ARCBOUND_RAVAGER).unwrap();
    let eat = |s: &GameState, food: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(food)],
            ..Payment::default()
        };
        activate(s, P0, id, 0, vec![], payment)
    };
    let find = |s: &GameState, card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    assert!(eat(&s, find(&s, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&eat(&s, find(&s, &MOX_PEARL)).unwrap());
    assert_eq!(s.power(id), Some(2));
    let thopter = find(&s, &ORNITHOPTER);
    let s = eat(&s, id).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(thopter)])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.power(thopter), Some(2));
    assert!(resolve_stack(&s).stack.is_empty());
}

/// Panoptic Mirror: X is the mana value of the card exiled, one copy is cast
/// each upkeep, of whichever exiled card you choose, a sorcery too.
#[test]
fn panoptic_mirror_copies_one_of_its_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[PANOPTIC_MIRROR])
        .hand(P0, &[LAVA_AXE, LIGHTNING_BOLT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mirror = on(&s, P0, &PANOPTIC_MIRROR);
    let i = ability_index(&s, mirror, "Imprint");
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = activate_x(&s, P0, mirror, i, vec![], Payment::from_pool(), 1).unwrap();
    let s = choose(&resolve_top(&s), P0, vec![bolt]);
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_top(&cast_the_copy(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 1, "the card stays");
}

/// Memnarch makes a permanent an artifact for good, then takes it.
#[test]
fn memnarch_takes_what_it_turned_into_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMNARCH])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 7)
        .unknown_library(P1, 3)
        .build();
    let memnarch = on(&s, P0, &MEMNARCH);
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let take = ability_index(&s, memnarch, "Gain control");
    assert!(activate(&s, P0, memnarch, take, vec![giant], Payment::from_pool()).is_err());
    let s = resolve_top(&using(
        &s,
        P0,
        memnarch,
        "Target permanent becomes",
        vec![giant],
    ));
    let s = resolve_top(&using(&s, P0, memnarch, "Gain control", vec![giant]));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let giant = on(&s, P0, &HILL_GIANT);
    assert!(
        s.characteristics(giant)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Gemini Engine's Twin is as big as the Engine is as it attacks, enters
/// attacking, and goes at end of combat.
#[test]
fn gemini_engine_brings_its_twin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GEMINI_ENGINE])
        .counters(P0, &GEMINI_ENGINE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let engine = on(&s, P0, &GEMINI_ENGINE);
    let s = resolve_top(&attack(&s, P0, &[engine], P1));
    let twin = *s.battlefield.iter().find(|o| **o != engine).unwrap();
    assert_eq!(face_name(&s, twin), "Twin");
    assert_eq!((s.power(twin), s.toughness(twin)), (Some(5), Some(6)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 10);
    assert_eq!(s.battlefield, [engine]);
}

/// Thought Dissector: it stops at an artifact card or the Xth card.
#[test]
fn thought_dissector_stops_at_x_or_an_artifact() {
    let used = |x: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[THOUGHT_DISSECTOR])
            .library(P1, &[FOREST, FOREST, ORNITHOPTER, FOREST])
            .mana(P0, ManaType::Blue, x)
            .build();
        let it = on(&s, P0, &THOUGHT_DISSECTOR);
        let i = ability_index(&s, it, "Target opponent reveals");
        let target = vec![Target::Player(P1)];
        resolve_top(&activate_x(&s, P0, it, i, target, Payment::from_pool(), x).unwrap())
    };
    for (x, milled) in [(0, 0), (1, 1), (2, 2)] {
        let s = used(x);
        assert_eq!(s.player(P1).graveyard.len(), milled, "X = {x}");
        assert!(has(&s, P0, &THOUGHT_DISSECTOR));
    }
    let s = used(4);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(has(&s, P0, &ORNITHOPTER) && !has(&s, P0, &THOUGHT_DISSECTOR));
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Trinisphere raises a cheap spell's whole cost to three, reductions
/// counted first, and does nothing while tapped.
#[test]
fn trinisphere_makes_cheap_spells_cost_three() {
    let bolt = |tapped: bool, mana: u32| {
        let s = Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, mana);
        let s = if tapped {
            s.battlefield_tapped(P1, &[TRINISPHERE])
        } else {
            s.battlefield(P1, &[TRINISPHERE])
        };
        let target = vec![Target::Player(P1)];
        try_cast(
            &s.build(),
            P0,
            &LIGHTNING_BOLT,
            target,
            Payment::from_pool(),
        )
    };
    assert!(bolt(false, 2).is_err());
    assert_eq!(bolt(false, 3).unwrap().player(P0).mana_pool.total(), 0);
    assert!(bolt(true, 1).is_ok());
}

/// Surestrike Trident: the creature deals the damage, and the Trident stays.
#[test]
fn surestrike_trident_throws_the_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &SURESTRIKE_TRIDENT, P0, &HILL_GIANT)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let s = resolve_top(&using(&s, P0, giant, "Unattach", vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert!(has(&s, P0, &SURESTRIKE_TRIDENT));
    let trident = on(&s, P0, &SURESTRIKE_TRIDENT);
    assert_eq!(s.object(trident).unwrap().attached_to, None);
}

/// Talon of Pain charges when another source of yours deals damage to an
/// opponent, not when it does itself.
#[test]
fn talon_of_pain_charges_by_other_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[TALON_OF_PAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let talon = on(&s, P0, &TALON_OF_PAIN);
    let charge = CounterKind::Named("charge".into());
    let s = resolve_stack(&go(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(s.object(talon).unwrap().counter(&charge), 1);
    let i = ability_index(&s, talon, "deals X damage");
    let paid = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            talon,
            charge.clone(),
            1,
        )])],
        ..Payment::from_pool()
    };
    let s = activate_x(&s, P0, talon, i, vec![Target::Player(P1)], paid, 1).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.object(talon).unwrap().counter(&charge), 0);
}

/// Mycosynth Lattice: everything is an artifact and colorless, and any mana
/// pays for any color.
#[test]
fn mycosynth_lattice_drains_the_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[MYCOSYNTH_LATTICE, HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let c = s.characteristics(giant).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.colors.is_empty());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(s.characteristics(bolt).unwrap().colors.is_empty());
    let s = resolve_top(&go(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(giant)]));
    assert!(!has(&s, P0, &HILL_GIANT));
}

/// Sundering Titan: one land of each basic land type, chosen by you, dies as
/// it enters and again as it leaves; a land may count for two types.
#[test]
fn sundering_titan_takes_one_of_each_type() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[SUNDERING_TITAN])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let forest = on(&s, P1, &FOREST);
    let s = resolve_top(&resolve_top(&go(&s, P0, &SUNDERING_TITAN, vec![])));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert_eq!(s.pending, None);
    let lands = |p| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.has_type(CardType::Land))
            .count()
    };
    assert_eq!((lands(P0), lands(P1)), (0, 1));
}

/// Lich's Tomb: at 0 or less life you play on, a permanent for each life.
#[test]
fn lichs_tomb_pays_in_permanents() {
    let s = Scenario::new()
        .life(P0, 2)
        .battlefield(P0, &[LICHS_TOMB, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
    assert_eq!((s.player(P0).life, s.is_finished()), (-1, false));
    let s = resolve_top(&s);
    let lands: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|o| face_name(&s, *o) == "Forest")
        .take(3)
        .collect();
    let s = choose(&s, P0, lands);
    assert_eq!(s.battlefield.len(), 2);
    assert!(!s.is_finished());
}
