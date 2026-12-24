//! Behaviour tests for the Battlebond (BBD) lands: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The two-headed lands: with one opponent they enter tapped, then tap for
/// either color.
#[test]
fn the_two_opponent_lands_enter_tapped_and_tap_for_two_colors() {
    use ManaType::*;
    for (land, colors) in [
        (&BOUNTIFUL_PROMENADE, [Green, White]),
        (&LUXURY_SUITE, [Black, Red]),
        (&MORPHIC_POOL, [Blue, Black]),
        (&SEA_OF_CLOUDS, [White, Blue]),
        (&SPIRE_GARDEN, [Red, Green]),
    ] {
        let s = Scenario::new().hand(P0, std::slice::from_ref(land)).build();
        let s = play_land(&s, P0, land);
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(land))
            .build();
        let it = bf(&s, P0, land);
        let i = s
            .abilities_of(it)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        for kind in [White, Blue, Black, Red, Green] {
            let tapped = activate_for_mana(&s, P0, it, i, Payment::default(), kind);
            assert_eq!(tapped.is_ok(), colors.contains(&kind), "{kind:?}");
        }
    }
}
