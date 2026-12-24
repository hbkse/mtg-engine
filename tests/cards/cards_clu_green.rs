//! Behaviour tests for the green cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Emissary Green: you vote first; two Treasures for each profit vote, and a
/// counter on each of your creatures for each security vote.
#[test]
fn emissary_green_pays_out_each_kind_of_vote() {
    let s = Scenario::new()
        .battlefield(P0, &[EMISSARY_GREEN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = s.find_on_battlefield(P0, &EMISSARY_GREEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let asked = resolve_top(&attack(&to_declare_attackers(&s), P0, &[me], P1));
    assert_eq!(queries::choice_labels(&asked), ["profit", "security"]);
    let treasures = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.characteristics(*id).unwrap().has_subtype("Treasure"))
            .count()
    };
    for (yours, theirs, profit) in [(0, 0, 2), (0, 1, 1), (1, 0, 1), (1, 1, 0)] {
        let s = option(&option(&asked, P0, yours), P1, theirs);
        assert!(s.pending.is_none());
        assert_eq!(treasures(&s), 2 * profit);
        let security = 2 - profit as i32;
        assert_eq!(s.power(me), Some(3 + security));
        assert_eq!(s.power(bears), Some(2 + security));
        assert_eq!(s.power(giant), Some(3), "not yours");
    }
}
