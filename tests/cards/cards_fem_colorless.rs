//! Behaviour tests for the colorless Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn delifs_cone_gives_life_for_an_unblocked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DELIFS_CONE, CRAW_WURM])
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &DELIFS_CONE,
            "isn't blocked",
            vec![Target::Object(wurm)],
        )
        .unwrap(),
    );
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[wurm], P1));
    let s = resolve_top(&act(&s, GameAction::declare_blockers(P1, vec![]).build()));
    for accept in [true, false] {
        let s = option(&s, P0, usize::from(accept));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        let lives = if accept { (26, 20) } else { (20, 14) };
        assert_eq!((s.player(P0).life, s.player(P1).life), lives);
    }
}

#[test]
fn delifs_cube_collects_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[DELIFS_CUBE, CRAW_WURM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &DELIFS_CUBE,
            "isn't blocked",
            vec![Target::Object(wurm)],
        )
        .unwrap(),
    );
    let s = hit_unblocked(&s, wurm);
    assert_eq!(s.player(P1).life, 20);
    let cube = s.object(bf(&s, P0, &DELIFS_CUBE)).unwrap();
    assert_eq!(cube.counter(&CounterKind::Named("cube".into())), 1);
}
