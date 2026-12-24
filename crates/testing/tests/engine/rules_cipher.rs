//! Cipher (rule 702.99): "If this spell is represented by a card, you may
//! exile this card encoded on a creature you control" and, while the card
//! is encoded, that creature has "Whenever this creature deals combat
//! damage to a player, you may copy the encoded card and you may cast the
//! copy without paying its mana cost" (702.99a-c). The test card: "Test
//! Code {1}{U}: Sorcery. Target player loses 1 life. Cipher".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn code() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-code"), "Test Code", "{1}{U}")
        .spell(
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .cipher()
}

fn exiled_named(s: &GameState, name: &str) -> Option<ObjectId> {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn position(codes: usize) -> GameState {
    let mut sc = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).mana(
        P0,
        ManaType::Blue,
        2 * codes as u32,
    );
    for _ in 0..codes {
        sc = sc.card_in_hand(P0, code());
    }
    sc.build()
}

/// Casts a Test Code at P1 and resolves it, answering the encode choice
/// with `on`.
fn cast_and_encode(s: &GameState, on: Option<ObjectId>) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Code").unwrap();
    let s = resolve_top(
        &cast_from(s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        ),
        "the creature is chosen on resolution: {:?}",
        s.pending
    );
    choose(&s, P0, on.into_iter().collect())
}

/// Accepts the encoded card's trigger: copies it and casts the copy free at
/// P1, then resolves the copy.
fn cast_the_copy(s: &GameState) -> GameState {
    let s = resolve_top(s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let copy = *copy;
    resolve_top(&cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap())
}

/// Rules 702.99a-b: resolved, the card is exiled encoded on the creature
/// chosen, and the creature has the encoded card's trigger: dealing
/// combat damage to a player, its controller casts a copy free.
#[test]
fn rule_702_99a_encoded_card_is_cast_again_on_combat_damage() {
    let s = position(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_encode(&s, Some(bears));
    assert_eq!(s.player(P1).life, 19);
    let exiled = exiled_named(&s, "Test Code").expect("exiled");
    assert_eq!(s.object(bears).unwrap().encoded, vec![exiled], "702.99b");
    assert!(s.player(P0).graveyard.is_empty());
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 17, "2 combat damage");
    let s = cast_the_copy(&s);
    assert_eq!(s.player(P1).life, 16, "the copy resolved");
    // A copy isn't represented by a card: nothing to encode.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(exiled_named(&s, "Test Code").is_some(), "still encoded");
}

/// Rule 702.99a: "you may": choosing no creature, the card goes to its
/// owner's graveyard as usual.
#[test]
fn rule_702_99a_declining_puts_it_in_the_graveyard() {
    let s = position(1);
    let s = cast_and_encode(&s, None);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(exiled_named(&s, "Test Code").is_none());
}

/// Rule 702.99b: two cards encoded on one creature each give it a
/// trigger.
#[test]
fn rule_702_99b_two_encoded_cards_trigger_twice() {
    let s = position(2);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_encode(&s, Some(bears));
    let s = cast_and_encode(&s, Some(bears));
    assert_eq!(s.object(bears).unwrap().encoded.len(), 2);
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.stack.len(), 2, "two triggers");
    let s = cast_the_copy(&s);
    let s = cast_the_copy(&s);
    assert_eq!(s.player(P1).life, 20 - 2 - 2 - 2);
}

/// Rule 702.99c: once the creature leaves the battlefield the card stays
/// in exile, encoded on nothing; the creature back is a new object with no
/// trigger.
#[test]
fn rule_702_99c_the_creature_leaving_ends_the_encoding() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, code())
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_encode(&s, Some(bears));
    let unsummon = s.find_in_hand(P0, &UNSUMMON).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            unsummon,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(exiled_named(&s, "Test Code").is_some(), "stays exiled");
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap())
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().encoded.is_empty());
    let abilities = s.characteristics(bears).unwrap().abilities.len();
    assert_eq!(abilities, 0, "no trigger");
}

/// Rule 702.99a: the trigger is the creature's while the card is encoded
/// (layer 6, 613.1f): the creature shows it.
#[test]
fn rule_702_99a_the_creature_has_the_trigger() {
    let s = position(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_encode(&s, Some(bears));
    let c = s.characteristics(bears).unwrap();
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );
}
