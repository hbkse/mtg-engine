//! Behaviour tests for the cards of M19 Gift Pack: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// The life comes with the destruction: no legal target, no life.
#[test]
fn vengeant_vampire_takes_a_creature_with_it() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VENGEANT_VAMPIRE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, DROWN_IN_SHAPELESSNESS])
        .build();
    let (vampire, giant) = (bf(&s, P0, &VENGEANT_VAMPIRE), bf(&s, P1, &HILL_GIANT));
    let mut s = play(&s, P0, &MURDER, obj(vampire));
    if s.pending.is_some() {
        s = choose_targets(&s, P0, obj(giant));
    }
    let done = resolve_stack(&s);
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(done.player(P0).life, 24);
    let gone = resolve_stack(&play(&s, P0, &DROWN_IN_SHAPELESSNESS, obj(giant)));
    assert_eq!(gone.player(P0).life, 20);
}

#[test]
fn rampaging_brontodon_counts_your_lands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAMPAGING_BRONTODON, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let brontodon = bf(&s, P0, &RAMPAGING_BRONTODON);
    let s = resolve_stack(&attack(&s, P0, &[brontodon], P1));
    assert_eq!(pt(&s, brontodon), (10, 10));
}
