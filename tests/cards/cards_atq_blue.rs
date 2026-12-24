//! Behaviour tests for the blue Antiquities (ATQ) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Pays the difference in mana value, or the card goes to the graveyard.
#[test]
fn transmute_artifact_pays_the_difference() {
    let s = Scenario::new()
        .hand(P0, &[TRANSMUTE_ARTIFACT])
        .battlefield(P0, &[SOL_RING])
        .library(P0, &[ICY_MANIPULATOR, ORNITHOPTER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRANSMUTE_ARTIFACT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let cheap = choose(&s, P0, vec![find_in_library(&s, P0, &ORNITHOPTER).unwrap()]);
    assert!(cheap.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    let asked = choose(
        &s,
        P0,
        vec![find_in_library(&s, P0, &ICY_MANIPULATOR).unwrap()],
    );
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert!(paid.find_on_battlefield(P0, &ICY_MANIPULATOR).is_some());
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    let declined = pay(&asked, P0, None);
    assert!(declined.find_in_graveyard(P0, &ICY_MANIPULATOR).is_some());
}

#[test]
fn power_artifact_leaves_one_mana_to_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[ICY_MANIPULATOR])
        .battlefield(P0, &[FOREST])
        .attached(P0, &POWER_ARTIFACT, P0, &ICY_MANIPULATOR)
        .build();
    let icy = bf(&s, P0, &ICY_MANIPULATOR);
    let forest = vec![Target::Object(bf(&s, P0, &FOREST))];
    let i = ability_index(&s, icy, "Tap target");
    assert!(activate(&s, P0, icy, i, forest, Payment::default()).is_err());
}
