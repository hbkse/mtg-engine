//! Midnight Hunt Commander (MIC): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The state with plenty of mana in this player's pool.
fn full(s: &GameState, p: PlayerId) -> GameState {
    let mut s = s.clone();
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.player_mut(p).mana_pool.add(m, 12);
    }
    s
}

/// Casts a card from hand with plenty of mana and lets it resolve.
fn spell(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(&full(s, p), p, card, targets, Payment::from_pool()))
}

/// The permanents with this name a player controls (rule 111.4: a token's
/// name ends in "Token").
fn named_all(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            s.characteristics(*id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .collect()
}

/// Casts it from the graveyard for its flashback cost with exactly `n` mana
/// of this color.
fn flashback(
    s: &GameState,
    card: &OracleId,
    mana: ManaType,
    n: u32,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(mana, n);
    let card = s.find_in_graveyard(P0, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, card, targets, payment)
}

// ----- Curse of Obsession ----------------------------------------------------------------------------------------------

#[test]
fn curse_of_obsession_draws_two_more_and_discards_everything() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_OBSESSION, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 9)
        .unknown_hand(P1, 1)
        .build();
    let s = spell(&s, P0, &CURSE_OF_OBSESSION, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P1).hand.len(), 4);
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "the other player's end step does nothing"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Visions of Ruin ---------------------------------------------------------------------------------------------------

#[test]
fn visions_of_ruin_pays_a_treasure_for_the_artifact() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_RUIN])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER, ASHNODS_ALTAR, GRIZZLY_BEARS])
        .build();
    let s = spell(&s, P0, &VISIONS_OF_RUIN, vec![]);
    let altar = bf(&s, P1, &ASHNODS_ALTAR);
    let s = choose(&s, P1, vec![altar]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert_eq!(named_all(&s, P0, "Treasure").len(), 1);
    bf(&s, P0, &ORNITHOPTER);
    assert!(flashback(&s, &VISIONS_OF_RUIN, ManaType::Red, 9, vec![]).is_err());
    let s = resolve_top(&flashback(&s, &VISIONS_OF_RUIN, ManaType::Red, 10, vec![]).unwrap());
    assert_eq!(named_all(&s, P0, "Treasure").len(), 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn visions_of_ruin_makes_nothing_without_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_RUIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = spell(&s, P0, &VISIONS_OF_RUIN, vec![]);
    assert!(s.permanents_controlled_by(P0).is_empty());
    bf(&s, P1, &GRIZZLY_BEARS);
}
