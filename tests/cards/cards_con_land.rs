//! Behaviour tests for the Conflux (CON) lands: each test activates the land
//! and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Ancient Ziggurat: {T}: one mana of any color, spent only on creature spells
/// (the whole cost, additional and alternative costs included).
#[test]
fn ancient_ziggurat_mana_is_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_ZIGGURAT])
        .hand(P0, &[LLANOWAR_ELVES, SHOCK])
        .build();
    let ziggurat = bf(&s, P0, &ANCIENT_ZIGGURAT);
    let s = activate_for_mana(&s, P0, ziggurat, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    // A noncreature spell can't use it.
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// Unstable Frontier: {T}: {C}; {T}: target land you control becomes the basic
/// land type of your choice until end of turn.
#[test]
fn unstable_frontier_changes_a_lands_type() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSTABLE_FRONTIER])
        .build();
    let frontier = bf(&s, P0, &UNSTABLE_FRONTIER);
    let colorless =
        activate_for_mana(&s, P0, frontier, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let s = Scenario::new()
        .battlefield(P0, &[UNSTABLE_FRONTIER, FOREST])
        .battlefield(P1, &[PLAINS])
        .build();
    let frontier = bf(&s, P0, &UNSTABLE_FRONTIER);
    let forest = bf(&s, P0, &FOREST);
    let plains = bf(&s, P1, &PLAINS);
    let i = ability_index(&s, frontier, "basic land type");
    assert!(
        activate(
            &s,
            P0,
            frontier,
            i,
            vec![Target::Object(plains)],
            Payment::default()
        )
        .is_err(),
        "a land you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            frontier,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = name(&s, P0, "Island");
    let types = s.characteristics(forest).unwrap().subtypes;
    assert_eq!(types.len(), 1, "one basic land type");
    assert_eq!(types[0], "Island", "it lost Forest");
}
