//! Behaviour tests for the colorless Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn the_everforger_copies_one_artifact_creature_or_equipment_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_EVERFORGER])
        .hand(P0, &[ORNITHOPTER, BONESPLITTER, MANALITH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let count = |s: &GameState, c: &OracleId| {
        s.permanents()
            .filter(|o| o.card.oracle_id.as_ref() == Some(c))
            .count()
    };
    // Neither an artifact that isn't a creature nor a creature that isn't
    // an artifact.
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &MANALITH, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    // Declined: it can still trigger this turn.
    let no = resolve_stack(&option(&s, P0, 0));
    assert_eq!(count(&no, &ORNITHOPTER), 1);
    let no = resolve_top(&cast(&no, P0, &BONESPLITTER, vec![], Payment::from_pool()));
    let no = resolve_stack(&option(&no, P0, 1));
    assert_eq!(count(&no, &BONESPLITTER), 2);

    let yes = option(&s, P0, 1);
    assert_eq!(yes.stack.len(), 2);
    let yes = resolve_stack(&yes);
    assert_eq!(count(&yes, &ORNITHOPTER), 2);
    assert_eq!(
        yes.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Ornithopter")
            .count(),
        1,
        "the copy is a token"
    );
    let yes = cast(&yes, P0, &BONESPLITTER, vec![], Payment::from_pool());
    assert_eq!(yes.stack.len(), 1, "once each turn");
}
