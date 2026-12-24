//! Duskmourn: House of Horror Commander (DSC) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Giggling Skitterspike: "Whenever this creature attacks, blocks, or
/// becomes the target of a spell, it deals damage equal to its power to each
/// opponent."
#[test]
fn giggling_skitterspike_attacking_and_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GIGGLING_SKITTERSPIKE])
        .step(Step::DeclareAttackers)
        .build();
    let toy = bf(&s, P0, &GIGGLING_SKITTERSPIKE);
    assert!(s.has_keyword(toy, Keyword::Indestructible));
    let s = resolve_top(&attack(&s, P0, &[toy], P1));
    assert_eq!(s.player(P1).life, 19);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIGGLING_SKITTERSPIKE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = block(&s, P0, bf(&s, P0, &GIGGLING_SKITTERSPIKE), bears);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Becoming the target of a spell, anyone's, above that spell; not of an
/// ability. Its ruling: gone as the ability resolves, its last power.
#[test]
fn giggling_skitterspike_targeted_by_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GIGGLING_SKITTERSPIKE])
        .counters(P0, &GIGGLING_SKITTERSPIKE, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[UNSUMMON, UNSUMMON])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let toy = bf(&s, P0, &GIGGLING_SKITTERSPIKE);
    let s = cast(&s, P1, &UNSUMMON, vec![obj(toy)], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let one = resolve_top(&s);
    assert_eq!(one.player(P1).life, 17);
    let s = cast(&s, P1, &UNSUMMON, vec![obj(toy)], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &GIGGLING_SKITTERSPIKE).is_some());
    assert_eq!(
        s.player(P1).life,
        14,
        "3 each, the last from its last power"
    );
}

/// "{5}: Monstrosity 5."
#[test]
fn giggling_skitterspike_becomes_monstrous_once() {
    let s = Scenario::new()
        .battlefield(P0, &[GIGGLING_SKITTERSPIKE])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let toy = bf(&s, P0, &GIGGLING_SKITTERSPIKE);
    let index = s
        .abilities_of(toy)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let monstrosity = |s: &GameState| {
        resolve_top(&activate(s, P0, toy, index, vec![], Payment::from_pool()).unwrap())
    };
    let s = monstrosity(&s);
    assert_eq!(pt(&s, toy), (6, 6));
    assert!(is_monstrous(&s, toy));
    assert_eq!(pt(&monstrosity(&s), toy), (6, 6));
}

/// Séance Board: "Morbid — At the beginning of each end step, if a creature
/// died this turn, put a soul counter on this artifact."
#[test]
fn seance_board_collects_a_soul_each_end_step_after_a_death() {
    let soul = CounterKind::Named("soul".into());
    let souls = |died: bool, active| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SEANCE_BOARD])
            .creature_died_this_turn(died)
            .build();
        let s = through_end_step(&s);
        s.object(bf(&s, P0, &SEANCE_BOARD)).unwrap().counter(&soul)
    };
    assert_eq!(souls(true, P0), 1);
    assert_eq!(souls(true, P1), 1, "each end step");
    assert_eq!(souls(false, P0), 0);
}

/// Séance Board: "Add X mana of any one color, where X is the number of soul
/// counters on this artifact. Spend this mana only to cast instant, sorcery,
/// Demon, and Spirit spells."
#[test]
fn seance_board_makes_restricted_mana() {
    let spirit = CardDefinition::creature(
        OracleId::new("test-spirit"),
        "Test Spirit",
        "{R}",
        &["Spirit"],
        1,
        1,
    );
    let bird = CardDefinition::creature(
        OracleId::new("test-bird"),
        "Test Bird",
        "{R}",
        &["Bird"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[SEANCE_BOARD])
        .counters(P0, &SEANCE_BOARD, CounterKind::Named("soul".into()), 3)
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, spirit)
        .card_in_hand(P0, bird)
        .build();
    let board = bf(&s, P0, &SEANCE_BOARD);
    let index = s
        .abilities_of(board)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, board, index, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let from_hand = |name| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(&s, P0, card, vec![], Payment::from_pool())
    };
    assert!(from_hand("Test Spirit").is_ok());
    assert!(from_hand("Test Bird").is_err());
    cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
}
