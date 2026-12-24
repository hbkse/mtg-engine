//! Behaviour tests for the blue Kaldheim Commander (KHC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Player `p` casts `card` from hand and the stack resolves.
fn play_out(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, targets, Payment::from_pool()))
}

/// Sage of the Beyond: "Spells you cast from anywhere other than your hand
/// cost {2} less to cast."
#[test]
fn sage_of_the_beyond_discounts_what_isnt_cast_from_hand() {
    let castable = |sage: bool, from_hand: bool, blue: u32| {
        let s = Scenario::new().mana(P0, ManaType::Blue, blue);
        let s = if sage {
            s.battlefield(P0, &[SAGE_OF_THE_BEYOND])
        } else {
            s
        };
        let s = if from_hand {
            s.hand(P0, &[THINK_TWICE])
        } else {
            s.graveyard(P0, &[THINK_TWICE])
        }
        .build();
        let (card, payment) = if from_hand {
            (s.find_in_hand(P0, &THINK_TWICE), Payment::from_pool())
        } else {
            let flashback = Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            };
            (s.find_in_graveyard(P0, &THINK_TWICE), flashback)
        };
        cast_from(&s, P0, card.unwrap(), vec![], payment).is_ok()
    };
    // Flashback {2}{U}.
    assert!(!castable(false, false, 2));
    assert!(castable(true, false, 1));
    // {1}{U} from hand, as printed.
    assert!(!castable(true, true, 1));
    assert!(castable(true, true, 2));
}

/// Spectral Deluge: "Return each creature your opponents control with
/// toughness X or less to its owner's hand, where X is the number of Islands
/// you control."
#[test]
fn spectral_deluge_counts_your_islands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPECTRAL_DELUGE])
        .battlefield(P0, &[ISLAND, ISLAND, RAIN_SLICKED_COPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, LLANOWAR_ELVES, ISLAND])
        .build();
    let s = play_out(&s, P0, &SPECTRAL_DELUGE, vec![]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Tales of the Ancestors: "Each player with fewer cards in hand than the
/// player with the most cards in hand draws cards equal to the difference."
#[test]
fn tales_of_the_ancestors_evens_the_hands() {
    let hands = |yours: usize, theirs: usize| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[TALES_OF_THE_ANCESTORS])
            .unknown_hand(P0, yours)
            .unknown_hand(P1, theirs)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let s = play_out(&s, P0, &TALES_OF_THE_ANCESTORS, vec![]);
        (
            s.player(P0).hand.len(),
            s.player(P1).hand.len(),
            s.player(P0).library.len() + s.player(P1).library.len(),
        )
    };
    assert_eq!(hands(1, 5), (5, 5, 14));
    assert_eq!(hands(4, 0), (4, 4, 14));
    assert_eq!(hands(2, 2), (2, 2, 18));
}
