//! Behaviour tests for the land Arabian Nights (ARN) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn diamond_valley_gives_the_sacrificed_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[DIAMOND_VALLEY, CRAW_WURM])
        .build();
    let valley = bf(&s, P0, &DIAMOND_VALLEY);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bf(&s, P0, &CRAW_WURM))],
        ..Payment::default()
    };
    let i = ability_index(&s, valley, "You gain life");
    let s = activate(&s, P0, valley, i, vec![], payment).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 24);
}

#[test]
fn library_of_alexandria_counts_seven_cards_exactly() {
    for (cards, able) in [(6, false), (7, true), (8, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[LIBRARY_OF_ALEXANDRIA])
            .unknown_hand(P0, cards)
            .unknown_library(P0, 2)
            .build();
        let library = bf(&s, P0, &LIBRARY_OF_ALEXANDRIA);
        let i = ability_index(&s, library, "Draw a card");
        assert_eq!(queries::can_activate(&s, P0, library, i), able);
    }
}
