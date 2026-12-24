//! Devoid (rule 702.114) and ingest (rule 702.115), the Eldrazi keywords,
//! and "colorless" as a quality (rule 105.2c).

use crate::common::*;

use mtg_engine::*;

fn drone() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-drone"),
        "Drone",
        "{1}{B}",
        &["Eldrazi", "Drone"],
        2,
        2,
    )
    .devoid()
}

/// Rule 702.114a: devoid is a characteristic-defining ability, "this object
/// is colorless", which functions everywhere: in hand, on the stack and on
/// the battlefield, though its mana cost is black.
#[test]
fn rule_702_114a_a_card_with_devoid_is_colorless_everywhere() {
    assert!(drone().colors.is_empty());
    assert!(drone().has_printed_keyword(Keyword::Devoid));
    let s = Scenario::new()
        .card_in_hand(P0, drone())
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Drone").unwrap();
    assert!(s.characteristics(card).unwrap().colors.is_empty());
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let mtg_engine::stack::StackSource::Spell(spell) = s.stack[0].source else {
        panic!("a spell")
    };
    assert!(s.characteristics(spell).unwrap().colors.is_empty());
    let s = resolve_top(&s);
    let id = s.find_on_battlefield_named(P0, "Drone").unwrap();
    assert!(s.characteristics(id).unwrap().colors.is_empty());
    assert!(s.has_keyword(id, Keyword::Devoid));
}

/// Rule 105.2c: "colorless" (`ObjectFilter::colorless`) is an object with
/// no color; a black creature isn't.
#[test]
fn rule_105_2c_colorless_is_no_color() {
    let black = CardDefinition::creature(OracleId::new("test-black"), "Black", "{B}", &[], 1, 1);
    let s = Scenario::new()
        .permanent(P0, drone())
        .permanent(P0, black)
        .build();
    let colorless = s.objects_matching(&ObjectFilter::creature().colorless(), P0, None);
    assert_eq!(
        colorless,
        vec![s.find_on_battlefield_named(P0, "Drone").unwrap()]
    );
}

/// Rule 702.115a: ingest, "Whenever this creature deals combat damage to a
/// player, that player exiles the top card of their library."
#[test]
fn rule_702_115a_ingest_exiles_the_damaged_players_top_card() {
    let ingester = CardDefinition::creature(
        OracleId::new("test-ingester"),
        "Ingester",
        "{1}",
        &["Eldrazi"],
        1,
        1,
    )
    .with_ability(Ability::ingest());
    let s = Scenario::new()
        .permanent(P0, ingester)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield_named(P0, "Ingester").unwrap();
    let mut s = s;
    s.object_mut(id).unwrap().summoning_sick = false;
    let s = hit_unblocked(&s, id);
    assert_eq!(s.stack.len(), 1, "ingest triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
}
