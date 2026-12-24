//! Edge of Eternities Commander (EOC) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Surge Conductor: another nontoken artifact of yours entering
/// proliferates; a token, another permanent or itself doesn't.
#[test]
fn surge_conductor_proliferates_for_nontoken_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(
            P0,
            &[SURGE_CONDUCTOR, SERVO_EXHIBITION, ORNITHOPTER, BEAR_CUB],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = play(&s, P0, &SURGE_CONDUCTOR, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &SERVO_EXHIBITION, vec![]);
    assert!(s.stack.is_empty(), "tokens");
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(s.stack.len(), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Moxite Refinery: X counters of any kinds from one artifact or creature
/// of yours, for X charge counters on an artifact or X +1/+1 counters on a
/// creature; only as a sorcery.
#[test]
fn moxite_refinery_turns_one_permanents_counters_into_others() {
    let plus = CounterKind::PlusOnePlusOne;
    let named = |name: &str| CounterKind::Named(name.into());
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[MOXITE_REFINERY, GRIZZLY_BEARS, SOL_RING, FOREST])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &GRIZZLY_BEARS, named("oil"), 1)
            .counters(P0, &GRIZZLY_BEARS, plus.clone(), 1)
            .counters(P0, &SOL_RING, named("charge"), 2)
            .counters(P0, &FOREST, named("oil"), 2)
            .counters(P1, &SERRA_ANGEL, plus.clone(), 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = board(P0);
    let refinery = bf(&s, P0, &MOXITE_REFINERY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ring = bf(&s, P0, &SOL_RING);
    let forest = bf(&s, P0, &FOREST);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let refine = |s: &GameState, mode, target, counters| {
        let action = GameAction::activate(P0, refinery, 0)
            .mode(mode)
            .targets(vec![Target::Object(target)])
            .x(2)
            .payment(Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(counters)],
                ..Payment::from_pool()
            })
            .build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let both = vec![(bears, named("oil"), 1), (bears, plus.clone(), 1)];
    let charges = vec![(ring, named("charge"), 2)];
    for (wrong, why) in [
        (
            vec![(bears, plus.clone(), 1), (ring, named("charge"), 1)],
            "two permanents",
        ),
        (vec![(forest, named("oil"), 2)], "a land"),
        (vec![(angel, plus.clone(), 2)], "an opponent's"),
    ] {
        assert!(refine(&s, 1, bears, wrong).is_err(), "{why}");
    }
    assert!(
        refine(&s, 0, bears, charges.clone()).is_err(),
        "mode 1: an artifact"
    );
    let charged = resolve_top(&refine(&s, 0, refinery, both.clone()).unwrap());
    let counter = |s: &GameState, id, kind: &CounterKind| s.object(id).unwrap().counter(kind);
    assert_eq!(counter(&charged, refinery, &named("charge")), 2);
    assert!(charged.object(bears).unwrap().counters.is_empty());
    let grown = resolve_top(&refine(&s, 1, angel, charges.clone()).unwrap());
    assert_eq!(counter(&grown, angel, &plus), 4);
    assert_eq!(counter(&grown, ring, &named("charge")), 0);
    let theirs = act(&board(P1), GameAction::pass(P1));
    assert!(
        refine(&theirs, 1, angel, charges).is_err(),
        "only as a sorcery"
    );
}

/// Solar Array: one mana of any color, and the next artifact spell this turn
/// gains sunburst: +1/+1 counters for a creature, charge counters otherwise;
/// two Arrays give it twice (its ruling).
#[test]
fn solar_array_gives_the_next_artifact_sunburst() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLAR_ARRAY, SOLAR_ARRAY])
        .hand(P0, &[ORNITHOPTER, HILL_GIANT, SOL_RING, MANA_VAULT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mut s = s;
    let arrays = s.find_all_on_battlefield(P0, &SOLAR_ARRAY);
    for (array, mana) in arrays.into_iter().zip([ManaType::Blue, ManaType::Red]) {
        s = activate_for_mana(&s, P0, array, 0, Payment::default(), mana).unwrap();
        assert!(s.stack.is_empty(), "a mana ability");
    }
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let charges = |s: &GameState, card: &OracleId| {
        let o = s.object(bf(s, P0, card)).unwrap();
        o.counter(&CounterKind::Named("charge".into()))
    };
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "both trigger");
    let s = resolve_stack(&s);
    assert_eq!(charges(&s, &SOL_RING), 2, "one color, twice");
    let s = resolve_stack(&cast(&s, P0, &MANA_VAULT, vec![], Payment::from_pool()));
    assert_eq!(charges(&s, &MANA_VAULT), 0);
}
