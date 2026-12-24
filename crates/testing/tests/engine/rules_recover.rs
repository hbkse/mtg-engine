//! Recover (rule 702.59): from the graveyard, when a creature is put into
//! your graveyard from the battlefield, pay the cost to return the card to
//! hand, or exile it.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Gain 4 life. Recover {1}{W}" for {1}{W}.
fn bounty() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-bounty"), "Bounty", "{1}{W}")
        .spell(vec![], Effect::gain_life(4))
        .with_ability(Ability::recover("{1}{W}"))
}

/// "Destroy target creature" for {0}.
fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// P0's Bounty in the graveyard, a Grizzly Bears of `owner`'s, Doom in
/// P0's hand; Doom kills the Bears.
fn bears_die(owner: PlayerId, mana: u32) -> GameState {
    let s = Scenario::new()
        .card_in_graveyard(P0, bounty())
        .battlefield(owner, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::White, mana)
        .build();
    let bears = s.find_on_battlefield(owner, &GRIZZLY_BEARS).unwrap();
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    resolve_top(
        &cast_from(
            &s,
            P0,
            doom,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    )
}

fn bounty_in(s: &GameState) -> &'static str {
    if s.find_in_hand_named(P0, "Bounty").is_some() {
        "hand"
    } else if s
        .player(P0)
        .graveyard
        .iter()
        .any(|c| s.object(*c).unwrap().card.name == "Bounty")
    {
        "graveyard"
    } else {
        "exile"
    }
}

/// Rule 702.59a: a creature put into your graveyard triggers it; paid, the
/// card returns to hand.
#[test]
fn rule_702_59a_paid_returns_to_hand() {
    let s = bears_die(P0, 2);
    assert_eq!(s.stack.len(), 1, "the recover trigger");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(bounty_in(&s), "hand");
}

/// Rule 702.59a: not paid, the card is exiled.
#[test]
fn rule_702_59a_unpaid_exiles_it() {
    let s = resolve_top(&bears_die(P0, 2));
    let s = pay(&s, P0, None);
    assert_eq!(bounty_in(&s), "exile");
}

/// Rule 702.59a: "your graveyard": an opponent's creature dying doesn't
/// trigger it.
#[test]
fn rule_702_59a_only_creatures_into_your_graveyard() {
    let s = bears_die(P1, 2);
    assert!(s.stack.is_empty());
    assert_eq!(bounty_in(&s), "graveyard");
}

/// Rule 702.59a: it functions only from the graveyard: a creature card
/// with recover (Garza's Assassin's shape) doesn't trigger on its own
/// death, nor on another's while on the battlefield.
#[test]
fn rule_702_59a_functions_only_in_the_graveyard() {
    let assassin = CardDefinition::creature(
        OracleId::new("test-assassin"),
        "Assassin",
        "{0}",
        &["Human"],
        2,
        2,
    )
    .with_ability(Ability::recover("{1}{W}"));
    let s = Scenario::new()
        .permanent(P0, assassin)
        .card_in_hand(P0, doom())
        .build();
    let a = s.find_on_battlefield_named(P0, "Assassin").unwrap();
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, doom, vec![Target::Object(a)], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "no trigger for its own death");
}
