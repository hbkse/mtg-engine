//! Neon Dynasty Commander (NEC): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Myojin of Grim Betrayal: every creature card put into any graveyard this
/// turn, from anywhere, comes to the battlefield under your control; older
/// ones and other cards stay.
#[test]
fn myojin_of_grim_betrayal_takes_this_turns_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MYOJIN_OF_GRIM_BETRAYAL, MURDER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS, SOL_RING])
        .graveyard_this_turn(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[MEMNITE])
        .build();
    let elemental = bf(&s, P1, &AIR_ELEMENTAL);
    let s = play(&s, P0, &MURDER, vec![Target::Object(elemental)]);
    let s = play(&s, P0, &MYOJIN_OF_GRIM_BETRAYAL, vec![]);
    let myojin = bf(&s, P0, &MYOJIN_OF_GRIM_BETRAYAL);
    assert!(s.has_keyword(myojin, Keyword::Indestructible));
    let i = ability_index(&s, myojin, "Remove an indestructible counter");
    let s = resolve_top(&activate(&s, P0, myojin, i, vec![], Payment::from_pool()).unwrap());
    for card in [GRIZZLY_BEARS, SERRA_ANGEL, AIR_ELEMENTAL] {
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &MEMNITE).is_some());
}

/// The NEC Myojins get their counter only when cast from hand.
#[test]
fn a_reanimated_nec_myojin_has_no_counter() {
    for card in [
        MYOJIN_OF_GRIM_BETRAYAL,
        MYOJIN_OF_CRYPTIC_DREAMS,
        MYOJIN_OF_TOWERING_MIGHT,
        MYOJIN_OF_ROARING_BLADES,
        MYOJIN_OF_BLOOMING_DAWN,
    ] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[REANIMATE])
            .graveyard(P0, std::slice::from_ref(&card))
            .build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let s = play(&s, P0, &REANIMATE, vec![Target::Object(target)]);
        let myojin = bf(&s, P0, &card);
        assert!(!s.has_keyword(myojin, Keyword::Indestructible));
        let i = ability_index(&s, myojin, "Remove an indestructible counter");
        assert!(activate(&s, P0, myojin, i, vec![], Payment::from_pool()).is_err());
    }
}
