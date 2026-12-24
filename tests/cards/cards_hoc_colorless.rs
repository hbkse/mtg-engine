//! Behaviour tests for the colorless cards of the Hobbit Eternal set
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

/// Bag End Banquet: three Foods as it enters, then "{T}: Add {C} for each
/// Food you control."
#[test]
fn bag_end_banquet_makes_three_foods_and_taps_for_them() {
    let s = Scenario::new()
        .hand(P0, &[BAG_END_BANQUET])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BAG_END_BANQUET,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_type(&s, P0, "Food"), 3);
    let id = bf(&s, P0, &BAG_END_BANQUET);
    let i = s
        .characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability (ruling)");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Long-Lost Lances: "During your turn, creatures you control that are
/// equipped have first strike and vigilance": any Equipment, and only on
/// your turn.
#[test]
fn long_lost_lances_helps_every_equipped_creature_on_your_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                BONESPLITTER,
                LONG_LOST_LANCES,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 3)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &LONG_LOST_LANCES,
            "Equip",
            vec![Target::Object(bears)],
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(!s.has_keyword(giant, Keyword::FirstStrike), "not equipped");
    let s = resolve_top(
        &use_ability(&s, P0, &BONESPLITTER, "Equip", vec![Target::Object(giant)]).unwrap(),
    );
    for id in [bears, giant] {
        assert!(s.has_keyword(id, Keyword::FirstStrike));
        assert!(s.has_keyword(id, Keyword::Vigilance));
    }
    assert!(!s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(pt(&s, bears), (4, 2));
    for id in [bears, giant] {
        assert!(!s.has_keyword(id, Keyword::FirstStrike));
        assert!(!s.has_keyword(id, Keyword::Vigilance));
    }
}
