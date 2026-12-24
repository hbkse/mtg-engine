//! Haunt (keyword ability 702.55): the permanent and spell forms, the
//! haunting link, and the haunted creature's death seen from exile.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn gain(n: i32) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    }
}

/// A 1/1 with haunt and "When this creature enters or the creature it
/// haunts dies, you gain 2 life."
fn thrull() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-thrull"),
        "Thrull",
        "{0}",
        &["Thrull"],
        1,
        1,
    )
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![],
        gain(2),
        "When this creature enters or the creature it haunts dies, you gain 2 life.",
    )
}

/// A {0} sorcery with haunt: "You gain 1 life. When the creature it haunts
/// dies, you gain 5 life."
fn haunting_spell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-seize"), "Seize", "{0}")
        .spell(vec![], gain(1))
        .with_ability(Ability::haunt_spell())
        .with_ability(
            Ability::when_haunted_dies(vec![], gain(5))
                .with_text("When the creature it haunts dies, you gain 5 life."),
        )
}

fn kill() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn kill_it(s: &GameState, p: PlayerId, what: ObjectId) -> GameState {
    let k = s.find_in_hand_named(p, "Kill").unwrap();
    resolve_top(&cast_from(s, p, k, vec![Target::Object(what)], Payment::default()).unwrap())
}

fn in_exile(s: &GameState, name: &str) -> Option<ObjectId> {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == name)
}

/// Rules 702.55a-c: the creature dies, is exiled haunting the target; when
/// the haunted creature dies, the ability works from exile.
#[test]
fn rule_702_55a_creature_haunt_and_the_haunted_creature_dying() {
    let s = Scenario::new()
        .permanent(P0, thrull())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, kill())
        .card_in_hand(P0, kill())
        .build();
    let thrull = s.find_on_battlefield_named(P0, "Thrull").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = kill_it(&s, P0, thrull);
    // The haunt trigger targets a creature.
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let card = in_exile(&s, "Thrull").expect("exiled haunting");
    assert_eq!(s.object(card).unwrap().haunting, Some(bears));
    // Rule 702.55c: the Bears die; the exiled card's ability triggers.
    let s = kill_it(&s, P0, bears);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// The enters half of "when this creature enters or the creature it haunts
/// dies" works on the battlefield.
#[test]
fn rule_603_6a_enters_half_of_the_pair() {
    let s = Scenario::new().card_in_hand(P0, thrull()).build();
    let id = s.find_in_hand_named(P0, "Thrull").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 608.2b: with its target gone, the haunt ability doesn't resolve:
/// the card stays in the graveyard.
#[test]
fn rule_702_55a_illegal_target_leaves_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .permanent(P0, thrull())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, kill())
        .card_in_hand(P0, kill())
        .build();
    let thrull = s.find_on_battlefield_named(P0, "Thrull").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = kill_it(&s, P0, thrull);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    // In response, the Bears die.
    let s = kill_it(&s, P0, bears);
    let s = resolve_top(&s);
    assert!(in_exile(&s, "Thrull").is_none());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Thrull")
    );
}

/// Rules 702.55a / 608.2n: the spell form triggers as the card is put into
/// the graveyard after resolving; the creature it haunts dying works from
/// exile.
#[test]
fn rule_702_55a_spell_haunt() {
    let s = Scenario::new()
        .card_in_hand(P0, haunting_spell())
        .card_in_hand(P0, kill())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand_named(P0, "Seize").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(in_exile(&s, "Seize").is_some());
    let s = kill_it(&s, P0, bears);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 26);
}

/// Rule 702.55a: "during its resolution": a countered haunt spell put into
/// the graveyard doesn't trigger.
#[test]
fn rule_702_55a_countered_spell_doesnt_haunt() {
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Negate", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .card_in_hand(P0, haunting_spell())
        .card_in_hand(P0, counter)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_in_hand_named(P0, "Seize").unwrap();
    let s = cast_from(&s, P0, id, vec![], Payment::default()).unwrap();
    let spell = s.stack.last().unwrap().source_object();
    let negate = s.find_in_hand_named(P0, "Negate").unwrap();
    let s = cast_from(
        &s,
        P0,
        negate,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Seize")
    );
}
