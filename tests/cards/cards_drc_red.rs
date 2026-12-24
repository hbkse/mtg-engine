//! Aetherdrift Commander (DRC) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Territorial Aetherkite: {E}{E}, then any amount of {E}: that much damage
/// to each other creature, as a reflexive trigger.
#[test]
fn territorial_aetherkite_burns_each_other_creature() {
    let mut s = Scenario::new()
        .hand(P0, &[TERRITORIAL_AETHERKITE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    s.player_mut(P0).set_energy(1);
    let mine = bf(&s, P0, &SERRA_ANGEL);
    let theirs = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&play(&s, P0, &TERRITORIAL_AETHERKITE, vec![]));
    assert_eq!(s.player(P0).energy(), 3);
    let three = option(&s, P0, 2);
    assert_eq!(three.player(P0).energy(), 0);
    assert_eq!(three.stack.len(), 1, "when you do");
    assert_eq!(three.object(mine).unwrap().damage, 0);
    let three = resolve_top(&three);
    assert_eq!(three.object(mine).unwrap().damage, 3);
    assert_eq!(three.object(theirs).unwrap().damage, 3);
    assert!(three.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let kite = bf(&three, P0, &TERRITORIAL_AETHERKITE);
    assert_eq!(three.object(kite).unwrap().damage, 0);

    let none = option(&s, P0, 3);
    assert_eq!(none.player(P0).energy(), 3);
    assert!(none.stack.is_empty(), "no trigger");
}
