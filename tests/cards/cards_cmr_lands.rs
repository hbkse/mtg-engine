//! Behaviour tests for the lands of Commander Legends (CMR).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "Unless you have two or more opponents": with one, they enter tapped.
/// Each taps for either of its colors.
#[test]
fn the_two_opponents_lands_enter_tapped_with_one_opponent() {
    use ManaType::*;
    for (land, colors) in [
        (REJUVENATING_SPRINGS, [Green, Blue]),
        (SPECTATOR_SEATING, [Red, White]),
        (UNDERGROWTH_STADIUM, [Black, Green]),
        (VAULT_OF_CHAMPIONS, [White, Black]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let mut s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert!(s.object(id).unwrap().tapped);
        s.object_mut(id).unwrap().tapped = false;
        for color in colors {
            let s = activate_for_mana(&s, P0, id, 1, Payment::default(), color).unwrap();
            assert_eq!(s.player(P0).mana_pool.get(color), 1, "{land}");
        }
    }
}
