//! Behaviour tests for the white cards whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

fn first_of_type(s: &GameState, p: PlayerId, subtype: &str) -> ObjectId {
    s.permanents_controlled_by(p)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .unwrap_or_else(|| panic!("no {subtype}"))
}

/// Apothecary White: "Whenever you attack, you create a Food token for each
/// player being attacked", and Foods tapped for that many Humans.
#[test]
fn apothecary_white_makes_food_and_taps_it_for_humans() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APOTHECARY_WHITE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let white = bf(&s, P0, &APOTHECARY_WHITE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[white, bears], P1));
    assert_eq!(of_type(&s, P0, "Food"), 1, "one player attacked");
    let food = first_of_type(&s, P0, "Food");
    let i = ability_index(&s, white, "Create X 1/1 white Human");
    assert!(
        activate_x(&s, P0, white, i, vec![], tapping(&[food]), 2).is_err(),
        "X is the number of Foods tapped"
    );
    let s = activate_x(&s, P0, white, i, vec![], tapping(&[food]), 1).unwrap();
    assert!(s.object(food).unwrap().tapped);
    let humans = of_type(&s, P0, "Human");
    let s = resolve_top(&s);
    assert_eq!(of_type(&s, P0, "Human"), humans + 1);
}

/// "Player being attacked": a planeswalker attacked isn't one.
#[test]
fn apothecary_white_makes_no_food_for_an_attacked_planeswalker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APOTHECARY_WHITE])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let white = bf(&s, P0, &APOTHECARY_WHITE);
    let jace = bf(&s, P1, &JACE_BELEREN);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: white,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = resolve_stack(&s);
    assert_eq!(of_type(&s, P0, "Food"), 0);
}
