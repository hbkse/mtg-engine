//! Jumpstart (JMP) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The Thriving lands: "This land enters tapped. As it enters, choose a color
/// other than [its own]. {T}: Add [its own] or one mana of the chosen color."
#[test]
fn thriving_lands_make_two_colors() {
    use ManaType::*;
    let lands = [
        (THRIVING_BLUFF, Red),
        (THRIVING_GROVE, Green),
        (THRIVING_HEATH, White),
        (THRIVING_ISLE, Blue),
        (THRIVING_MOOR, Black),
    ];
    for (land, own) in lands {
        let others = [White, Blue, Black, Red, Green]
            .into_iter()
            .filter(|c| *c != own)
            .collect::<Vec<_>>();
        for chosen in &others {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&land))
                .build();
            let s = play_land(&s, P0, &land);
            let color = [White, Blue, Black, Red, Green]
                .iter()
                .position(|c| c == chosen);
            let s = option(&s, P0, color.unwrap());
            let id = bf(&s, P0, &land);
            assert!(s.object(id).unwrap().tapped);
            let mut s = s;
            s.object_mut(id).unwrap().tapped = false;
            let is_activated = |a: &Ability| matches!(a, Ability::Activated(_));
            let tap = s.abilities_of(id).iter().position(is_activated).unwrap();
            for mana in [White, Blue, Black, Red, Green, Colorless] {
                let made = activate_for_mana(&s, P0, id, tap, Payment::default(), mana);
                assert_eq!(made.is_ok(), mana == own || mana == *chosen, "{mana:?}");
                if let Ok(s) = made {
                    assert_eq!(s.player(P0).mana_pool.units[0].kind, mana);
                }
            }
        }
    }
}
