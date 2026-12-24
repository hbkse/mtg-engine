//! Behaviour tests for the red Antiquities (ATQ) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The spell can't be one a second Goblin Artisans already targets.
#[test]
fn goblin_artisans_cant_share_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[ORNITHOPTER])
        .battlefield(P0, &[GOBLIN_ARTISANS, GOBLIN_ARTISANS])
        .library(P0, &[SHOCK])
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    let thopter = vec![Target::Object(spell_at(&s, 0))];
    let s = use_ability(&s, P0, &GOBLIN_ARTISANS, "Flip a coin", thopter.clone()).unwrap();
    let other = s
        .permanents()
        .find(|o| !o.tapped && o.card.oracle_id.as_ref() == Some(&GOBLIN_ARTISANS))
        .unwrap()
        .id;
    let i = ability_index(&s, other, "Flip a coin");
    assert!(activate(&s, P0, other, i, thopter, Payment::default()).is_err());
    let s = resolve_stack(&s);
    let drew = s.find_in_hand(P0, &SHOCK).is_some();
    assert_eq!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some(), drew);
}
