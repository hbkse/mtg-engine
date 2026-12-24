//! Forgotten Realms Commander (AFC): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The game's next dice, with `sides` sides, come up `naturals`.
fn rigged(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

// ----- Sword of Hours

/// Attacking puts a +1/+1 counter; then the roll must beat the damage
/// dealt, or be a 12, to double them.
#[test]
fn sword_of_hours_doubles_counters_on_a_high_roll() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .attached(P0, &SWORD_OF_HOURS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let counters = |s: &GameState| {
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&s), 3);
    let s = to_damage(&s);
    assert_eq!((s.player(P1).life, s.stack.len()), (15, 1));
    assert_eq!(
        counters(&resolve_top(&rigged(&s, 12, &[5]))),
        3,
        "not greater"
    );
    assert_eq!(counters(&resolve_top(&rigged(&s, 12, &[6]))), 6);
}

/// 12 or more damage: only a 12 doubles.
#[test]
fn sword_of_hours_doubles_on_a_twelve() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 12)
        .attached(P0, &SWORD_OF_HOURS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_damage(&resolve_top(&attack(&s, P0, &[bears], P1)));
    let counters = |s: &GameState| {
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(counters(&resolve_top(&rigged(&s, 12, &[11]))), 13);
    assert_eq!(counters(&resolve_top(&rigged(&s, 12, &[12]))), 26);
}

/// Damage to a blocker counts; if the creature dies first, the die is still
/// rolled.
#[test]
fn sword_of_hours_rolls_even_if_the_creature_died() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, FEYWILD_TRICKSTER])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .attached(P0, &SWORD_OF_HOURS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let s = to_damage(&block(&to_declare_blockers(&s), P1, dragon, bears));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_stack(&rigged(&s, 12, &[12]));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name.starts_with("Faerie Dragon"))
            .count(),
        1
    );
}

// ----- Clay Golem

/// Rolling is part of the cost: X is known on the stack, so another
/// activation may answer a bad roll; once it's monstrous the later ones do
/// nothing, but still roll.
#[test]
fn clay_golem_grows_by_the_die_it_rolled_to_pay() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CLAY_GOLEM, VRONDISS_RAGE_OF_ANCIENTS])
        .battlefield(P1, &[SOL_RING])
        .build();
    let golem = bf(&s, P0, &CLAY_GOLEM);
    let ring = bf(&s, P1, &SOL_RING);
    let s = use_ability(&rigged(&s, 8, &[2]), P0, &CLAY_GOLEM, "Roll a d8", vec![]).unwrap();
    assert_eq!((s.stack.len(), s.stack[0].x), (2, 2), "and Vrondiss saw it");
    let s = use_ability(&rigged(&s, 8, &[7]), P0, &CLAY_GOLEM, "Roll a d8", vec![]).unwrap();
    // Vrondiss's trigger, then the second activation.
    let s = option(&resolve_top(&s), P0, 0);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, golem), (11, 11));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    let s = resolve_top(&option(&resolve_top(&s), P0, 0));
    assert_eq!(pt(&s, golem), (11, 11), "already monstrous");
    assert!(s.stack.is_empty() && s.pending.is_none());
    let again = use_ability(&s, P0, &CLAY_GOLEM, "Roll a d8", vec![]).unwrap();
    assert_eq!(again.stack.len(), 2, "rolled again");
}
