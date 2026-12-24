//! Behaviour tests for the multicolour Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Anurid Brushhopper: away, and back at the next end step.
#[test]
fn anurid_brushhopper_hops_out_and_back() {
    let s = Scenario::new()
        .battlefield(P0, &[ANURID_BRUSHHOPPER])
        .hand(P0, &[SHOCK, OPT])
        .build();
    let it = s.find_on_battlefield(P0, &ANURID_BRUSHHOPPER).unwrap();
    let paid = Payment {
        additional: s
            .player(P0)
            .hand
            .iter()
            .map(|c| AdditionalCost::Discard(*c))
            .collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, it, 0, vec![], paid).unwrap());
    assert_eq!(s.exile.len(), 1);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &ANURID_BRUSHHOPPER).is_some());
}

/// Hunting Grounds: only at threshold, only for an opponent's spell.
#[test]
fn hunting_grounds_drops_a_creature_at_threshold() {
    for (cards, enters) in [(6, false), (7, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[HUNTING_GROUNDS])
            .graveyard(P0, &vec![FOREST; cards])
            .hand(P0, &[HILL_GIANT])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build();
        let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        if enters {
            let s = choose(&s, P0, vec![giant]);
            assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
        } else {
            assert_eq!(s.player(P0).life, 18);
        }
    }
}

/// Mirari's Wake: one more mana of the land's type.
#[test]
fn miraris_wake_doubles_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRARIS_WAKE, FOREST, GRIZZLY_BEARS])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.power(bears), Some(3));
}

/// Phantom Nishoba: life for its damage, a counter for the damage it stops.
#[test]
fn phantom_nishoba_gains_life_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTOM_NISHOBA])
        .counters(P0, &PHANTOM_NISHOBA, CounterKind::PlusOnePlusOne, 7)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let it = s.find_on_battlefield(P0, &PHANTOM_NISHOBA).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[it], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, it);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!((s.player(P0).life, s.power(it)), (27, Some(6)));
}
