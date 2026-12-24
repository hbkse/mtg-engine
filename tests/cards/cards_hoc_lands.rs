//! Behaviour tests for the land cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this subtype the player controls.
fn count_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| s.characteristics(o.id).unwrap().has_subtype(subtype))
        .count()
}

/// Dragon-Cursed Halls: "Until end of turn, target creature gains 'Whenever
/// this creature deals combat damage to a player, create a Treasure
/// token.'"
#[test]
fn dragon_cursed_halls_gives_a_treasure_trigger_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_CURSED_HALLS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &DRAGON_CURSED_HALLS,
            "Until end of turn",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    let s = resolve_stack(&hit_unblocked(&s, bears));
    assert_eq!(count_type(&s, P0, "Treasure"), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = hit_unblocked(&s, bears);
    assert!(s.stack.is_empty(), "it lost the ability");
}
