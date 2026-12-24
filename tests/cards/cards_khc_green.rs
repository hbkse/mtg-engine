//! Behaviour tests for the green Kaldheim Commander (KHC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Crown of Skemfar: "Enchanted creature gets +1/+1 for each Elf you control
/// and has reach"; "{2}{G}: Return this card from your graveyard to your
/// hand."
#[test]
fn crown_of_skemfar_counts_your_elves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CROWN_OF_SKEMFAR, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, ELVISH_WARRIOR])
        .battlefield(P1, &[ELVISH_ARCHERS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cast_at = |s: &GameState, card: &OracleId, target: ObjectId| {
        let targets = vec![Target::Object(target)];
        resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
    };
    let s = cast_at(&s, &CROWN_OF_SKEMFAR, bears);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let s = cast_at(&s, &MURDER, bf(&s, P0, &ELVISH_WARRIOR));
    assert_eq!(pt(&s, bears), (3, 3), "it changes with them");
    let s = Scenario::new()
        .graveyard(P0, &[CROWN_OF_SKEMFAR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &CROWN_OF_SKEMFAR,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(s.find_in_hand(P0, &CROWN_OF_SKEMFAR).is_some());
}
