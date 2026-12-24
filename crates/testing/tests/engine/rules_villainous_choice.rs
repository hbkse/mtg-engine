//! Facing a villainous choice (rule 701.55).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "[Players] face a villainous choice — You gain 3 life and may draw a card,
/// or that player discards a card" for {B}.
fn villainy(players: PlayerRef) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-villainy"), "Villainy", "{B}").spell(
        vec![],
        Effect::faces_villainous_choice(
            players,
            [
                (
                    "You gain 3 life and may draw a card",
                    Effect::seq(vec![
                        Effect::gain_life(3),
                        Effect::Optional {
                            effect: Box::new(Effect::draw(1)),
                        },
                    ]),
                ),
                (
                    "That player discards a card",
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    },
                ),
            ],
        ),
    )
}

/// "If an opponent would face a villainous choice, they face that choice an
/// additional time."
fn valeyard() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-valeyard"), "Test Valeyard", "{B}")
        .with_ability(Ability::additional_villainous_choice(Who::Opponent))
}

/// P0 casts `villainy(players)` with `permanents` on P0's side; P1 has two
/// cards in hand.
fn faced(players: PlayerRef, permanents: Vec<CardDefinition>) -> GameState {
    let s = Scenario::new()
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .card_in_hand(P0, villainy(players))
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1);
    let s = permanents.into_iter().fold(s, |s, c| s.permanent(P0, c));
    let s = s.build();
    let spell = s.player(P0).hand[0];
    resolve_stack(&cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap())
}

fn chooser(s: &GameState) -> PlayerId {
    s.pending.as_ref().expect("a decision").player()
}

/// Rule 701.55a: the player facing it chooses, in the card's words; the
/// choices within the option are the controller's.
#[test]
fn rule_701_55a_that_player_chooses_an_option() {
    let s = faced(PlayerRef::EachOpponent, vec![]);
    assert_eq!(chooser(&s), P1);
    assert_eq!(
        queries::choice_labels(&s),
        [
            "You gain 3 life and may draw a card",
            "That player discards a card"
        ]
    );
    let gained = option(&s, P1, 0);
    assert_eq!(gained.player(P0).life, 23);
    assert_eq!(chooser(&gained), P0, "you may draw");
    let discarding = option(&s, P1, 1);
    assert_eq!(chooser(&discarding), P1);
    let card = discarding.player(P1).hand[0];
    let s = choose(&discarding, P1, vec![card]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 701.55b: an impossible option may be chosen; as much as possible is
/// done.
#[test]
fn rule_701_55b_an_impossible_option() {
    let s = Scenario::new()
        .library(P0, &[FOREST; 8])
        .card_in_hand(P0, villainy(PlayerRef::EachOpponent))
        .mana(P0, ManaType::Black, 1)
        .build();
    let spell = s.player(P0).hand[0];
    let s = resolve_stack(&cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P1, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 701.55c: an additional time, the whole process each time, and the
/// options may differ. An effect about opponents doesn't reach its controller.
#[test]
fn rule_701_55c_facing_it_an_additional_time() {
    let s = faced(PlayerRef::EachOpponent, vec![valeyard()]);
    let s = option(&s, P1, 0);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(chooser(&s), P1, "again");
    let s = option(&s, P1, 1);
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    assert!(s.pending.is_none());

    let s = option(&faced(PlayerRef::Controller, vec![valeyard()]), P0, 1);
    assert!(s.pending.is_none());
}

/// Rule 701.55d: one player at a time, in APNAP order, each option's actions
/// before the next player chooses.
#[test]
fn rule_701_55d_in_apnap_order() {
    let s = faced(PlayerRef::EachPlayer, vec![]);
    assert_eq!(chooser(&s), P0);
    let s = option(&s, P0, 0);
    assert_eq!(chooser(&s), P0, "you may draw");
    let s = option(&s, P0, 1);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (23, 1));
    assert_eq!(chooser(&s), P1);
}
