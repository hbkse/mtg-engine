//! Behaviour tests for the cards of Marvel Super Heroes Commander: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn gargantos_enters_with_counters_and_doubles_them() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GARGANTOS_THE_ENDBRINGER])
        .build();
    let s = play(&s, P0, &GARGANTOS_THE_ENDBRINGER, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GARGANTOS_THE_ENDBRINGER)), (3, 3));

    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[GARGANTOS_THE_ENDBRINGER])
            .counters(
                P0,
                &GARGANTOS_THE_ENDBRINGER,
                CounterKind::PlusOnePlusOne,
                3,
            ),
        P0,
    );
    let gargantos = bf(&s, P0, &GARGANTOS_THE_ENDBRINGER);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, gargantos), (6, 6));
    // There is no other opponent for his damage to go on to.
    let s = resolve_stack(&hit_unblocked(&s, gargantos));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
}
