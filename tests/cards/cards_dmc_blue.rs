//! Behaviour tests for the blue cards of Dominaria United Commander (DMC).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents `player` controls with this name.
fn called(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name.trim_end_matches(" Token") == name)
        })
        .map(|o| o.id)
        .collect()
}

/// Emperor Mihail II: Merfolk spells from the top of the library, and {1}
/// for a Merfolk token with each Merfolk spell cast from anywhere.
#[test]
fn emperor_mihail_casts_merfolk_from_the_top() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[EMPEROR_MIHAIL_II])
        .library(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT, GRIZZLY_BEARS])
        .build();
    assert!(s.may_look_at_top_of_library(P0));
    let top = s.player(P0).library[0];
    let s = cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let asked = resolve_top(&s);
    let declined = pay(&asked, P0, None);
    assert!(called(&declined, P0, "Merfolk").is_empty());
    let s = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(called(&s, P0, "Merfolk").len(), 1);
    assert_eq!(s.stack.len(), 1, "the spell is still there");
    let s = resolve_top(&s);
    let bears = s.player(P0).library[0];
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}
