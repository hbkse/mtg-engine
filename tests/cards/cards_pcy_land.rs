//! Behaviour tests for the Prophecy land (PCY) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Rhystic Cave: a mana ability that resolves at once, asking each player
/// for {1}; if one pays there's no mana. It can't be used while paying.
#[test]
fn rhystic_cave_adds_mana_unless_someone_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[RHYSTIC_CAVE])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let cave = s.find_on_battlefield(P0, &RHYSTIC_CAVE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let tapping = Payment {
        mana_sources: vec![ManaSource::new(cave, 0, Some(ManaType::Green))],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &LLANOWAR_ELVES, vec![], tapping).is_err());
    let s = activate_for_mana(&s, P0, cave, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
    let s = pay(&s, P0, None);
    let paid = pay(&s, P1, Some(Payment::tap(&[forest])));
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    let s = pay(&s, P1, None);
    assert_eq!(s.priority, Some(P0));
    assert!(try_cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()).is_ok());
}
