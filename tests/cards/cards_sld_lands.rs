//! Behaviour tests for the land cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const LABORATORY: OracleId = HAVENGUL_LABORATORY_HAVENGUL_MYSTERY;

/// Three Clues sacrificed this turn: it transforms and brings a creature
/// back; when that creature leaves, it transforms again. Two aren't enough.
#[test]
fn havengul_laboratory_transforms_after_three_clues() {
    let clue = || cards::token(&cards::token_ids::CLUE).unwrap();
    let run = |clues: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[LABORATORY])
            .permanent(P0, clue())
            .permanent(P0, clue())
            .permanent(P0, clue())
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[HILL_GIANT])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 6)
            .unknown_library(P0, 5)
            .build();
        for _ in 0..clues {
            let clue = s.find_all_on_battlefield(P0, &cards::token_ids::CLUE)[0];
            let i = ability_index(&s, clue, "Draw a card");
            s = resolve_top(&activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap());
        }
        through_end_step(&s)
    };
    let s = run(2);
    assert_eq!(
        face_name(&s, bf(&s, P0, &LABORATORY)),
        "Havengul Laboratory"
    );
    let s = run(3);
    let land = bf(&s, P0, &LABORATORY);
    assert_eq!(face_name(&s, land), "Havengul Mystery");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(face_name(&s, land), "Havengul Laboratory");
}

/// "{4}, {T}: Investigate" in front; "{T}, Pay 1 life: Add {B}" behind, and
/// another creature leaving doesn't turn it back.
#[test]
fn havengul_mystery_pays_life_for_black() {
    let s = Scenario::new()
        .battlefield(P0, &[LABORATORY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &LABORATORY, "Investigate", vec![]).unwrap());
    bf(&s, P0, &cards::token_ids::CLUE);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[LABORATORY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    assert!(s.stack.is_empty());
    let land = bf(&s, P0, &LABORATORY);
    let i = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, land, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}
