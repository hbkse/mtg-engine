//! Incubate (keyword action 701.53) and the Incubator, a double-faced token
//! (rules 111.10i, 701.27a): it enters with its +1/+1 counters (122.6a) and
//! transforms into a 0/0 Phyrexian artifact creature.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn incubate_spell(n: i32) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-incubate"), "Incubate test", "{0}")
        .spell(vec![], Effect::incubate(Amount::Fixed(n)))
}

fn cast_test_spell(s: &GameState, spell: CardDefinition) -> GameState {
    let name = spell.name.clone();
    let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
    let card = s.find_in_hand_named(P0, &name).unwrap();
    resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    )
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Rules 701.53 / 701.53a / 111.10i: incubate 2 creates an Incubator token — a
/// colorless Incubator artifact, not a creature — with two +1/+1 counters
/// on it.
#[test]
fn incubate_creates_an_incubator_artifact_with_counters() {
    let s = cast_test_spell(&Scenario::new().build(), incubate_spell(2));
    let incubator = s
        .find_on_battlefield_named(P0, "Incubator Token")
        .expect("an Incubator token");
    let card = s.characteristics(incubator).unwrap();
    assert!(card.is_token);
    assert!(card.has_type(CardType::Artifact));
    assert!(!card.is_creature(), "rule 111.10i: not a creature yet");
    assert!(card.has_subtype("Incubator"));
    assert!(card.colors.is_empty());
    assert_eq!(plus_counters(&s, incubator), 2);
}

/// Rules 111.10i / 701.53b / 701.27a: "{2}: Transform this token." turns it
/// over to its back face, a 0/0 colorless Phyrexian artifact creature: the
/// same permanent, with its counters.
#[test]
fn an_incubator_transforms_into_a_phyrexian_artifact_creature() {
    let s = cast_test_spell(
        &Scenario::new().mana(P0, ManaType::Colorless, 2).build(),
        incubate_spell(3),
    );
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let s = resolve_top(&activate(&s, P0, incubator, 0, vec![], Payment::from_pool()).unwrap());
    let card = s.characteristics(incubator).expect("the same permanent");
    assert_eq!(card.name, "Phyrexian Token");
    assert!(card.is_token);
    assert!(card.is_creature() && card.has_type(CardType::Artifact));
    assert!(card.has_subtype("Phyrexian"));
    assert!(card.colors.is_empty());
    assert_eq!((card.power, card.toughness), (Some(3), Some(3)));
}

/// Rule 701.53a: incubate 0 still creates the token, with no counters; once
/// transformed it's a 0/0 creature and dies (704.5f).
#[test]
fn incubate_zero_creates_a_token_that_dies_once_transformed() {
    let s = cast_test_spell(
        &Scenario::new().mana(P0, ManaType::Colorless, 2).build(),
        incubate_spell(0),
    );
    let incubator = s
        .find_on_battlefield_named(P0, "Incubator Token")
        .expect("created with no counters");
    assert_eq!(plus_counters(&s, incubator), 0);
    let s = resolve_top(&activate(&s, P0, incubator, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Phyrexian Token").is_none());
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_none());
}

/// Rules 122.6a / 614.1c: the counters a token is created with are put on
/// it as it enters, so "that many plus one" (Kami of Whispered Hopes) adds
/// one; with incubate 0 there are none to add to.
#[test]
fn counters_an_incubator_enters_with_are_modified_by_replacement_effects() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_WHISPERED_HOPES])
        .build();
    let s = cast_test_spell(&s, incubate_spell(2));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);

    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_WHISPERED_HOPES])
        .build();
    let s = cast_test_spell(&s, incubate_spell(0));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 0);
}

/// Rule 122.6: counters a token enters with count as being put on it, by
/// its controller (122.6a).
#[test]
fn an_incubator_entering_with_counters_has_counters_put_on_it() {
    let s = cast_test_spell(&Scenario::new().build(), incubate_spell(2));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::CountersPut { object, count: 2, by, .. }
            if *object == incubator && *by == P0
    )));
}

/// Rule 707.8a: a token copy of an Incubator is a double-faced token too,
/// and can transform.
#[test]
fn a_copy_of_an_incubator_is_double_faced() {
    let s = cast_test_spell(&Scenario::new().build(), incubate_spell(1));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Copy test", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
        },
    );
    let s = Scenario::new().card_in_hand(P0, copy).add_to(&s);
    let card = s.find_in_hand_named(P0, "Copy test").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(incubator)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let copies: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| *id != incubator && s.object(*id).unwrap().card.name == "Incubator Token")
        .collect();
    assert_eq!(copies.len(), 1);
    assert!(s.object(copies[0]).unwrap().card.is_double_faced());
}
