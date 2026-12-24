//! Behaviour tests for the blue cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn glint_raker_digs_for_an_artifact_by_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[GLINT_RAKER, MIND_STONE])
        .library(P0, &[FOREST, SOL_RING, MEMNITE, SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let raker = bf(&s, P0, &GLINT_RAKER);
    assert_eq!(pt(&s, raker), (3, 3), "Mind Stone's mana value is 2");
    let s = resolve_top(&hit_unblocked(&s, raker));
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).library.len(), 4);
    let yes = option(&s, P0, 1);
    let ring = find_in_library(&yes, P0, &SOL_RING).unwrap();
    let yes = choose(&yes, P0, vec![ring]);
    assert!(yes.find_in_hand(P0, &SOL_RING).is_some());
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert!(yes.find_in_graveyard(P0, &MEMNITE).is_some());
    assert_eq!(yes.player(P0).library.len(), 1);
}

#[test]
fn march_of_progress_copies_one_or_each_artifact_creature() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_PROGRESS])
        .battlefield(P0, &[ORNITHOPTER, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[DARKSTEEL_MYR])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let cast_on = |id| {
        try_cast(
            &s,
            P0,
            &MARCH_OF_PROGRESS,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(cast_on(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    assert!(cast_on(bf(&s, P1, &DARKSTEEL_MYR)).is_err());
    let one = resolve_top(&cast_on(bf(&s, P0, &MEMNITE)).unwrap());
    assert_eq!(one.find_all_on_battlefield(P0, &MEMNITE).len(), 2);
    assert_eq!(one.find_all_on_battlefield(P0, &ORNITHOPTER).len(), 1);
    let overloaded = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    };
    let each = resolve_top(&cast(&s, P0, &MARCH_OF_PROGRESS, vec![], overloaded));
    assert_eq!(each.find_all_on_battlefield(P0, &MEMNITE).len(), 2);
    assert_eq!(each.find_all_on_battlefield(P0, &ORNITHOPTER).len(), 2);
    assert_eq!(each.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
    assert_eq!(each.permanents_controlled_by(P0).len(), 5);
}
