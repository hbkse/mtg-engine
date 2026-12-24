//! Behaviour tests for the lands whose first printing in scope is in
//! Ravnica: Clue Edition (CLU): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

/// The ten rooms: "This land enters tapped. {T}: Add [one of two]. {4},
/// {T}: Investigate."
#[test]
fn clu_rooms_enter_tapped_make_two_colors_and_investigate() {
    use ManaType::*;
    let rooms = [
        (BALLROOM, White, Black),
        (BILLIARD_ROOM, Black, Red),
        (CONSERVATORY, Green, White),
        (DINING_ROOM, Red, Green),
        (HALL, Red, White),
        (KITCHEN, Green, Blue),
        (LIBRARY, Blue, Red),
        (LOUNGE, Black, Green),
        (SECRET_PASSAGE, Blue, Black),
        (STUDY, White, Blue),
    ];
    for (room, a, b) in rooms {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&room))
            .build();
        let s = play_land(&s, P0, &room);
        assert!(s.object(bf(&s, P0, &room)).unwrap().tapped);
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&room))
            .mana(P0, Colorless, 4)
            .build();
        let land = bf(&s, P0, &room);
        for kind in [White, Blue, Black, Red, Green, Colorless] {
            let made = activate_for_mana(&s, P0, land, 1, Payment::from_pool(), kind);
            assert_eq!(made.is_ok(), kind == a || kind == b, "{room} {kind:?}");
            if let Ok(made) = made {
                assert_eq!(made.player(P0).mana_pool.total(), 5);
            }
        }
        let i = ability_index(&s, land, "Investigate");
        let s = activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap();
        assert!(s.object(land).unwrap().tapped);
        assert_eq!(s.player(P0).mana_pool.total(), 0);
        assert_eq!(of_type(&resolve_top(&s), P0, "Clue"), 1);
    }
}
