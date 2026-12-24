//! Party (rules 700.8, 700.8a-c): up to one each of Cleric, Rogue,
//! Warrior and Wizard among the creatures a player controls, each creature
//! filling one slot, counted as the largest such set.

use crate::common::*;
use mtg_engine::*;

fn creature(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

fn party_size() -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::PartySize,
    }
}

fn size(cards: Vec<CardDefinition>) -> i32 {
    let mut b = Scenario::new();
    for c in cards {
        b = b.permanent(P0, c);
    }
    b.build().evaluate_amount(&party_size(), P0, None)
}

#[test]
fn a_party_counts_one_creature_per_slot() {
    // Rule 700.8: two Clerics fill one slot.
    assert_eq!(size(vec![]), 0);
    assert_eq!(
        size(vec![
            creature("A", &["Human", "Cleric"]),
            creature("B", &["Cleric"])
        ]),
        1
    );
    assert_eq!(
        size(vec![
            creature("A", &["Cleric"]),
            creature("B", &["Rogue"]),
            creature("C", &["Warrior"]),
            creature("D", &["Wizard"]),
        ]),
        4
    );
}

#[test]
fn a_creature_of_several_party_types_fills_only_one_slot_the_best_way() {
    // Rule 700.8b: a Cleric Rogue and a Rogue are a party of two (the
    // first is the Cleric), not one.
    assert_eq!(
        size(vec![
            creature("A", &["Cleric", "Rogue"]),
            creature("B", &["Rogue"])
        ]),
        2
    );
    // A Cleric Rogue alone is one.
    assert_eq!(size(vec![creature("A", &["Cleric", "Rogue"])]), 1);
    // Three creatures that can only be Clerics or Rogues are two.
    assert_eq!(
        size(vec![
            creature("A", &["Cleric", "Rogue"]),
            creature("B", &["Cleric"]),
            creature("C", &["Rogue"]),
        ]),
        2
    );
}

#[test]
fn changelings_and_is_also_creatures_fill_any_free_slot() {
    // Rules 702.73a / 604.3: every creature type, read through layer 4.
    let changeling = creature("Shifter", &["Shapeshifter"]).with_keywords(&[Keyword::Changeling]);
    let also = creature("Paragon", &["Elf"]).with_ability(Ability::is_also_creature_types(&[
        "Cleric", "Rogue", "Warrior", "Wizard",
    ]));
    assert_eq!(
        size(vec![
            changeling,
            also,
            creature("C", &["Cleric"]),
            creature("D", &["Cleric"]),
        ]),
        3
    );
}

#[test]
fn only_creatures_are_in_a_party() {
    // Rule 700.8: creatures the player controls; an opponent's don't count.
    let s = Scenario::new()
        .permanent(P0, creature("A", &["Cleric"]))
        .permanent(P1, creature("B", &["Rogue"]))
        .build();
    assert_eq!(s.evaluate_amount(&party_size(), P0, None), 1);
    assert_eq!(s.evaluate_amount(&party_size(), P1, None), 1);
}
