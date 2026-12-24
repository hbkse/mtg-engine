//! Behaviour tests for the Reality Fracture Commander (FRC) land cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Turbulent Crater, Shore and Wetlands: "This land enters tapped unless
/// your opponents control eight or more lands."
#[test]
fn turbulent_lands_wait_for_eight_opposing_lands() {
    for (land, types) in [
        (&TURBULENT_CRATER, ["Swamp", "Mountain"]),
        (&TURBULENT_SHORE, ["Plains", "Island"]),
        (&TURBULENT_WETLANDS, ["Island", "Swamp"]),
    ] {
        let enters = |yours: usize, theirs: usize| {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(land))
                .battlefield(P0, &vec![FOREST; yours])
                .battlefield(P1, &vec![FOREST; theirs])
                .battlefield(P1, &[GRIZZLY_BEARS])
                .build();
            let s = play_land(&s, P0, land);
            let id = bf(&s, P0, land);
            let chars = s.characteristics(id).unwrap();
            assert!(types.iter().all(|t| chars.has_subtype(t)));
            s.object(id).unwrap().tapped
        };
        assert!(enters(9, 7));
        assert!(!enters(0, 8));
    }
}
