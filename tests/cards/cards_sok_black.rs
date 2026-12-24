//! Behaviour tests for the black Saviors of Kamigawa (SOK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pain's Reward: "Each player may bid life. You start the bidding with a
/// bid of any number. In turn order, each player may top the high bid. The
/// bidding ends if the high bid stands. The high bidder loses life equal to
/// the high bid and draws four cards." Ruling: a bid may be more life than
/// the player has.
#[test]
fn pains_reward_goes_to_the_high_bidder() {
    let s = Scenario::new()
        .hand(P0, &[PAINS_REWARD])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &PAINS_REWARD, vec![], Payment::from_pool()));
    let s = option(&s, P0, 5);
    let stands = option(&s, P1, 0);
    assert_eq!(stands.player(P0).life, 15);
    assert_eq!(stands.player(P0).hand.len(), 4);
    assert_eq!(stands.player(P1).hand.len(), 0);
    let s = option(&option(&s, P1, 6), P0, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
    assert_eq!(s.player(P1).hand.len(), 4);
    assert_eq!(s.player(P0).hand.len(), 0);
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Choice of Damnations: they name a number; you choose between the life and
/// the permanents they don't keep.
#[test]
fn choice_of_damnations_life_or_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CHOICE_OF_DAMNATIONS])
        .battlefield(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&go(&s, P0, &CHOICE_OF_DAMNATIONS, vec![Target::Player(P1)]));
    let s = option(&s, P1, 2);
    assert_eq!(option(&s, P0, 0).player(P1).life, 18);
    let s = option(&s, P0, 1);
    let keep = vec![on(&s, P1, &FOREST), on(&s, P1, &SWAMP)];
    let s = choose(&s, P1, keep);
    assert_eq!(s.battlefield.len(), 2);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
}
