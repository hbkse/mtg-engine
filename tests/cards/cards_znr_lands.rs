//! Behaviour tests for the land Zendikar Rising (ZNR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Brightclimb Pathway // Grimclimb Pathway (rule 712.9): either face may
/// be played; it enters untapped with that face up and taps for that
/// face's color.
#[test]
fn brightclimb_pathway_is_played_by_either_face() {
    let s = Scenario::new()
        .hand(P0, &[BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY])
        .build();
    let id = s
        .find_in_hand(P0, &BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY)
        .unwrap();
    for (back_face, name, color) in [
        (false, "Brightclimb Pathway", ManaType::White),
        (true, "Grimclimb Pathway", ManaType::Black),
    ] {
        let s = act(
            &s,
            GameAction::play_land(P0, id).back_face(back_face).build(),
        );
        let land = s
            .find_on_battlefield(P0, &BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY)
            .unwrap();
        assert_eq!(face_name(&s, land), name);
        assert!(!s.object(land).unwrap().tapped);
        let s = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1, "{name}");
        assert_eq!(s.player(P0).mana_pool.total(), 1);
    }
}

/// The playable query offers both faces of a Pathway (rule 712.9).
#[test]
fn brightclimb_pathway_offers_both_faces() {
    let s = Scenario::new()
        .hand(P0, &[BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY])
        .build();
    let labels: Vec<String> = queries::playable_lands(&s, P0)
        .cards
        .into_iter()
        .map(|c| c.label)
        .collect();
    assert_eq!(
        labels,
        vec!["Play Brightclimb Pathway", "Play Grimclimb Pathway"]
    );
}

/// Clearwater, Cragcrown, Needleverge and Riverglide Pathway (rule 712.9):
/// either face may be played; it enters untapped with that face up and taps
/// for that face's color.
#[test]
fn the_other_pathways_are_played_by_either_face() {
    for (card, faces) in [
        (
            CLEARWATER_PATHWAY_MURKWATER_PATHWAY,
            [
                ("Clearwater Pathway", ManaType::Blue),
                ("Murkwater Pathway", ManaType::Black),
            ],
        ),
        (
            CRAGCROWN_PATHWAY_TIMBERCROWN_PATHWAY,
            [
                ("Cragcrown Pathway", ManaType::Red),
                ("Timbercrown Pathway", ManaType::Green),
            ],
        ),
        (
            NEEDLEVERGE_PATHWAY_PILLARVERGE_PATHWAY,
            [
                ("Needleverge Pathway", ManaType::Red),
                ("Pillarverge Pathway", ManaType::White),
            ],
        ),
        (
            RIVERGLIDE_PATHWAY_LAVAGLIDE_PATHWAY,
            [
                ("Riverglide Pathway", ManaType::Blue),
                ("Lavaglide Pathway", ManaType::Red),
            ],
        ),
        (
            BARKCHANNEL_PATHWAY_TIDECHANNEL_PATHWAY,
            [
                ("Barkchannel Pathway", ManaType::Green),
                ("Tidechannel Pathway", ManaType::Blue),
            ],
        ),
        (
            BLIGHTSTEP_PATHWAY_SEARSTEP_PATHWAY,
            [
                ("Blightstep Pathway", ManaType::Black),
                ("Searstep Pathway", ManaType::Red),
            ],
        ),
        (
            DARKBORE_PATHWAY_SLITHERBORE_PATHWAY,
            [
                ("Darkbore Pathway", ManaType::Black),
                ("Slitherbore Pathway", ManaType::Green),
            ],
        ),
        (
            HENGEGATE_PATHWAY_MISTGATE_PATHWAY,
            [
                ("Hengegate Pathway", ManaType::White),
                ("Mistgate Pathway", ManaType::Blue),
            ],
        ),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_in_hand(P0, &card).unwrap();
        let labels: Vec<String> = queries::playable_lands(&s, P0)
            .cards
            .into_iter()
            .map(|c| c.label)
            .collect();
        assert_eq!(
            labels,
            vec![
                format!("Play {}", faces[0].0),
                format!("Play {}", faces[1].0)
            ]
        );
        for (back_face, (name, color)) in faces.iter().enumerate() {
            let s = act(
                &s,
                GameAction::play_land(P0, id)
                    .back_face(back_face == 1)
                    .build(),
            );
            let land = s.find_on_battlefield(P0, &card).unwrap();
            assert_eq!(face_name(&s, land), *name);
            assert!(!s.object(land).unwrap().tapped);
            let s = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
            assert_eq!(s.player(P0).mana_pool.get(*color), 1, "{name}");
        }
    }
}
