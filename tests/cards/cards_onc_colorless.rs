//! Behaviour tests for the colorless cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn glistening_sphere_enters_tapped_and_proliferates() {
    let mut s = Scenario::new()
        .hand(P0, &[GLISTENING_SPHERE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    s.player_mut(P1).set_poison(2);
    let s = cast(&s, P0, &GLISTENING_SPHERE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.object(bf(&s, P0, &GLISTENING_SPHERE)).unwrap().tapped);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 3);
}

#[test]
fn glistening_sphere_makes_three_mana_once_corrupted() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GLISTENING_SPHERE])
        .build();
    let sphere = bf(&s, P0, &GLISTENING_SPHERE);
    let i = s.abilities_of(sphere).len() - 1;
    let tap = |s: &GameState, i| {
        let action = GameAction::activate(P0, sphere, i)
            .mana_choice(ManaType::Green)
            .build();
        apply(s, action, &ApplyFlags::NONE).map(|s| s.player(P0).mana_pool.units.len())
    };
    assert!(tap(&s, i).is_err());
    assert_eq!(tap(&s, i - 1).unwrap(), 1);
    s.player_mut(P1).set_poison(3);
    assert_eq!(tap(&s, i).unwrap(), 3);
}

#[test]
fn lux_artillery_gives_artifact_creature_spells_sunburst() {
    let s = Scenario::new()
        .hand(P0, &[MYR_ENFORCER, MIND_STONE])
        .battlefield(P0, &[LUX_ARTILLERY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 6)
        .build();
    let enforcer = cast(&s, P0, &MYR_ENFORCER, vec![], Payment::from_pool());
    assert_eq!(enforcer.stack.len(), 2);
    let enforcer = resolve_stack(&enforcer);
    let myr = bf(&enforcer, P0, &MYR_ENFORCER);
    assert_eq!(pt(&enforcer, myr), (7, 7), "three colours of mana");
    let stone = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    assert_eq!(stone.stack.len(), 1, "not a creature");
}

#[test]
fn lux_artillery_fires_with_thirty_counters() {
    let end = |on_bears: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[LUX_ARTILLERY, GRIZZLY_BEARS, SOL_RING, FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, on_bears)
            .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 10)
            .counters(P0, &FOREST, CounterKind::Named("charge".into()), 10)
            .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 10)
            .build();
        through_end_step(&s).player(P1).life
    };
    assert_eq!(end(19), 20);
    assert_eq!(end(20), 10);
}

#[test]
fn urtet_makes_untaps_and_grows_myr() {
    let s = Scenario::new()
        .hand(P0, &[MEMNITE, MYR_ENFORCER])
        .battlefield(P0, &[URTET_REMNANT_OF_MEMNARCH])
        .battlefield_tapped(P0, &[SILVER_MYR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Construct");
    let s = resolve_top(&s);
    let s = resolve_stack(&cast(&s, P0, &MYR_ENFORCER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield_named(P0, "Myr Token").is_some());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(!s.object(bf(&s, P0, &SILVER_MYR)).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

#[test]
fn urtet_puts_three_counters_on_each_myr_only_on_your_turn() {
    for active in [P0, P1] {
        let s = pool_for(
            Scenario::new()
                .active_player(active)
                .battlefield(P0, &[URTET_REMNANT_OF_MEMNARCH, SILVER_MYR, MEMNITE]),
            P0,
            "{W}{U}{B}{R}{G}",
        )
        .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let grown = use_ability(&s, P0, &URTET_REMNANT_OF_MEMNARCH, "three +1/+1", vec![]);
        assert_eq!(grown.is_ok(), active == P0);
        if let Ok(s) = grown {
            let s = resolve_top(&s);
            assert_eq!(pt(&s, bf(&s, P0, &SILVER_MYR)), (4, 4));
            assert_eq!(pt(&s, bf(&s, P0, &URTET_REMNANT_OF_MEMNARCH)), (5, 5));
            assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (1, 1));
        }
    }
}
