//! Behaviour tests for the white Lorwyn Eclipsed Commander (ECC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn shapeshifters(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Shapeshifter Token")
        .map(|o| o.id)
        .collect()
}

/// Belonging: three Shapeshifters of every creature type; encored, its
/// token brings three more, must attack, and is sacrificed at the end step.
#[test]
fn belonging_makes_shapeshifters_and_encores() {
    let s = plenty(Scenario::new(), P0).hand(P0, &[BELONGING]).build();
    let s = resolve_stack(&play(&s, P0, &BELONGING, vec![]));
    let made = shapeshifters(&s);
    assert_eq!(made.len(), 3);
    assert_eq!(pt(&s, made[0]), (1, 1));
    assert!(s.characteristics(made[0]).unwrap().has_subtype("Goblin"));

    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[BELONGING])
        .build();
    let s = activate_from_graveyard(&s, P0, &BELONGING, "Encore", Payment::from_pool());
    exiled(&s, &BELONGING);
    let s = resolve_stack(&s);
    assert_eq!(shapeshifters(&s).len(), 3, "the token's own ability");
    let token = bf(&s, P0, &BELONGING);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = through_end_step(&attack(&s, P0, &[token], P1));
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_on_battlefield(P0, &BELONGING).is_none());
    assert_eq!(shapeshifters(&s).len(), 3, "only the encored token");
}
