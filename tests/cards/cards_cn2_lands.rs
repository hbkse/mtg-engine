//! Behaviour tests for the lands of Conspiracy: Take the Crown (CN2): each
//! test plays the card and checks the result against its Oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Throne of the High City: {C}, or {4}, {T} and itself for the crown.
#[test]
fn throne_of_the_high_city_crowns_you() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THRONE_OF_THE_HIGH_CITY])
        .build();
    let throne = bf(&s, P0, &THRONE_OF_THE_HIGH_CITY);
    let mana = activate(&s, P0, throne, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 10);
    let s = use_ability(
        &s,
        P0,
        &THRONE_OF_THE_HIGH_CITY,
        "become the monarch",
        vec![],
    );
    let s = resolve_top(&s.unwrap());
    assert_eq!(s.monarch, Some(P0));
    assert!(s.find_in_graveyard(P0, &THRONE_OF_THE_HIGH_CITY).is_some());
}
