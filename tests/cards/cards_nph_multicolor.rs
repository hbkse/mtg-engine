//! Behaviour tests for the multicolor New Phyrexia (NPH) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Jor Kadeen, the Prevailer: "First strike. Metalcraft — Creatures you
/// control get +3/+0 as long as you control three or more artifacts."
#[test]
fn jor_kadeen_pumps_the_team_with_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[JOR_KADEEN_THE_PREVAILER, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let jor = s
        .find_on_battlefield(P0, &JOR_KADEEN_THE_PREVAILER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(jor, Keyword::FirstStrike));
    assert_eq!(s.power(bears), Some(2), "two artifacts aren't enough");
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                JOR_KADEEN_THE_PREVAILER,
                GRIZZLY_BEARS,
                SOL_RING,
                FLAYER_HUSK,
                VIRIDIAN_CLAW,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let jor = s
        .find_on_battlefield(P0, &JOR_KADEEN_THE_PREVAILER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.power(jor), Some(8));
    assert_eq!(s.power(giant), Some(3), "only your creatures");
}
