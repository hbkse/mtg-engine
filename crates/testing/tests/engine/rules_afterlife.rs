//! Afterlife (rule 702.135): "When this permanent is put into a graveyard
//! from the battlefield, create N 1/1 white and black Spirit creature
//! tokens with flying."

use crate::cards::token_ids::SPIRIT_1_1_WHITE_BLACK;
use crate::common::*;
use mtg_engine::*;

fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn spirits(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id == Some(SPIRIT_1_1_WHITE_BLACK))
        .map(|o| o.id)
        .collect()
}

/// Kills the creature `def` (P0's) with P0's own removal spell; returns the
/// state with every trigger resolved.
fn kill(def: CardDefinition) -> GameState {
    let name = def.name.clone();
    let s = Scenario::new()
        .permanent(P0, def)
        .card_in_hand(P0, doom())
        .build();
    let me = s.find_on_battlefield_named(P0, &name).unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let mut s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Rule 702.135a: afterlife 2 makes two 1/1 white and black flying Spirits
/// for the permanent's controller.
#[test]
fn rule_702_135a_afterlife_creates_spirits_when_it_dies() {
    let def = CardDefinition::creature(
        OracleId::new("test-oligarch"),
        "Test Oligarch",
        "{0}",
        &["Human"],
        2,
        1,
    )
    .with_ability(Ability::afterlife(2));
    let s = kill(def);
    let tokens = spirits(&s, P0);
    assert_eq!(tokens.len(), 2);
    let c = s.characteristics(tokens[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert!(c.colors.contains(&Color::White) && c.colors.contains(&Color::Black));
    assert!(s.has_keyword(tokens[0], Keyword::Flying));
    assert!(spirits(&s, P1).is_empty());
}

/// Rule 702.135b: each instance triggers separately.
#[test]
fn rule_702_135b_each_afterlife_triggers() {
    let def = CardDefinition::creature(
        OracleId::new("test-twice"),
        "Test Twice",
        "{0}",
        &["Human"],
        2,
        1,
    )
    .with_ability(Ability::afterlife(1))
    .with_ability(Ability::afterlife(1));
    let s = Scenario::new()
        .permanent(P0, def)
        .card_in_hand(P0, doom())
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Twice").unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.stack.len(), 2, "two afterlife triggers");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(spirits(&s, P0).len(), 2);
}

/// Rule 702.135a: a permanent that leaves for anywhere but a graveyard
/// doesn't trigger it.
#[test]
fn rule_702_135a_afterlife_needs_the_graveyard() {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Test Exile", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::exile(Objects::Target(0)),
    );
    let def = CardDefinition::creature(
        OracleId::new("test-oligarch"),
        "Test Oligarch",
        "{0}",
        &["Human"],
        2,
        1,
    )
    .with_ability(Ability::afterlife(1));
    let s = Scenario::new()
        .permanent(P0, def)
        .card_in_hand(P0, exile)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Oligarch").unwrap();
    let card = s.find_in_hand_named(P0, "Test Exile").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(me)], Payment::from_pool()).unwrap(),
    );
    assert!(s.stack.is_empty());
    assert!(spirits(&s, P0).is_empty());
}
