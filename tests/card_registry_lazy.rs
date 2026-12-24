//! The compiled card registry is lazy: nothing is built until a lookup, and
//! a lookup builds only the card it asks for. (Its own test binary, so no
//! other test has built cards first.)

use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn a_lookup_builds_only_that_card() {
    assert!(cards::built_cards().is_empty(), "nothing built at start");

    assert!(cards::card(&ARMASAUR_GUIDE).is_some());
    assert_eq!(cards::built_cards(), vec![ARMASAUR_GUIDE]);

    // An id no card has builds nothing.
    assert_eq!(cards::card(&OracleId::new("not-a-card")), None);
    assert_eq!(cards::built_cards(), vec![ARMASAUR_GUIDE]);

    // A second lookup of the same card builds nothing new; another card
    // is built alone.
    assert!(cards::card(&ARMASAUR_GUIDE).is_some());
    assert!(cards::card(&LIGHTNING_BOLT).is_some());
    let mut both = vec![ARMASAUR_GUIDE, LIGHTNING_BOLT];
    both.sort();
    assert_eq!(cards::built_cards(), both);
}
