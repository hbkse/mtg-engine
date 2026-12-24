//! Shadows over Innistrad (SOI): lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// A snarl-style land, the basic lands it reveals, one it doesn't, and the
/// colors it taps for.
fn check_lands() -> Vec<(OracleId, [OracleId; 2], OracleId, [ManaType; 2])> {
    vec![
        (
            CHOKED_ESTUARY,
            [ISLAND, SWAMP],
            FOREST,
            [ManaType::Blue, ManaType::Black],
        ),
        (
            FOREBODING_RUINS,
            [SWAMP, MOUNTAIN],
            ISLAND,
            [ManaType::Black, ManaType::Red],
        ),
        (
            FORTIFIED_VILLAGE,
            [FOREST, PLAINS],
            ISLAND,
            [ManaType::Green, ManaType::White],
        ),
        (
            GAME_TRAIL,
            [MOUNTAIN, FOREST],
            ISLAND,
            [ManaType::Red, ManaType::Green],
        ),
        (
            PORT_TOWN,
            [PLAINS, ISLAND],
            FOREST,
            [ManaType::White, ManaType::Blue],
        ),
    ]
}

/// Revealing either land type from the hand keeps the land untapped (and
/// declining taps it); a matching land on the battlefield doesn't count; it
/// taps for either of its colors.
#[test]
fn the_reveal_lands_enter_untapped_with_a_land_type_revealed() {
    for (land_card, types, other, colors) in check_lands() {
        for t in &types {
            let s = Scenario::new()
                .hand(P0, &[land_card.clone(), t.clone()])
                .build();
            let s = play_land(&s, P0, &land_card);
            let land = enter_choice_for(&s, &land_card);
            assert!(!option(&s, P0, 1).object(land).unwrap().tapped);
            assert!(option(&s, P0, 0).object(land).unwrap().tapped);
        }
        let s = Scenario::new()
            .hand(P0, &[land_card.clone(), other.clone()])
            .battlefield(P0, &types)
            .build();
        let s = play_land(&s, P0, &land_card);
        assert!(s.pending.is_none(), "nothing to reveal");
        let land = bf(&s, P0, &land_card);
        assert!(s.object(land).unwrap().tapped);

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land_card))
            .build();
        let land = bf(&s, P0, &land_card);
        for color in colors {
            let tapped = activate_for_mana(&s, P0, land, 1, Payment::default(), color).unwrap();
            assert_eq!(tapped.player(P0).mana_pool.get(color), 1);
        }
    }
}

#[test]
fn drownyard_temple_returns_from_the_graveyard_for_three() {
    let s = Scenario::new().battlefield(P0, &[DROWNYARD_TEMPLE]).build();
    let t = bf(&s, P0, &DROWNYARD_TEMPLE);
    let tapped = act(&s, GameAction::activate(P0, t, 0).build());
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = Scenario::new()
        .graveyard(P0, &[DROWNYARD_TEMPLE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let g = s.find_in_graveyard(P0, &DROWNYARD_TEMPLE).unwrap();
    let i = ability_index(&s, g, "Return this card");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let back = bf(&s, P0, &DROWNYARD_TEMPLE);
    assert!(s.object(back).unwrap().tapped);
    // Not from the hand.
    let s = Scenario::new()
        .hand(P0, &[DROWNYARD_TEMPLE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(s.find_in_graveyard(P0, &DROWNYARD_TEMPLE).is_none());
}

#[test]
fn warped_landscape_sacrifices_to_fetch_a_tapped_basic() {
    let s = Scenario::new()
        .battlefield(P0, &[WARPED_LANDSCAPE])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let w = bf(&s, P0, &WARPED_LANDSCAPE);
    let tapped = act(&s, GameAction::activate(P0, w, 0).build());
    assert_eq!(
        tapped.player(P0).mana_pool.get(ManaType::Colorless),
        3,
        "2 + 1"
    );
    let i = ability_index(&s, w, "Search your library");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search: {other:?}"),
    };
    assert_eq!(cands.len(), 2);
    let s = choose(&s, P0, vec![cands[0]]);
    assert!(s.find_in_graveyard(P0, &WARPED_LANDSCAPE).is_some());
    let land = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name != "Warped Landscape")
        .unwrap();
    assert!(land.tapped);
}

#[test]
fn westvale_abbey_makes_clerics_and_transforms_into_ormendahl() {
    let s = Scenario::new()
        .battlefield(P0, &[WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let a = bf(&s, P0, &WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE);
    let tapped = act(&s, GameAction::activate(P0, a, 0).build());
    assert_eq!(
        tapped.player(P0).mana_pool.get(ManaType::Colorless),
        6,
        "5 + 1"
    );
    let i = ability_index(&s, a, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    let cleric = tokens_named(&s, P0, "Human Cleric Token");
    assert_eq!(cleric.len(), 1);
    assert_eq!(
        (s.power(cleric[0]), s.toughness(cleric[0])),
        (Some(1), Some(1))
    );
}

#[test]
fn westvale_abbey_sacrifices_five_creatures_to_become_ormendahl() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let a = bf(&s, P0, &WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let i = ability_index(&s, a, "Sacrifice five creatures");
    // Four creatures aren't enough.
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![],
            Payment {
                additional: bears[..4]
                    .iter()
                    .map(|b| AdditionalCost::Sacrifice(*b))
                    .collect(),
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        a,
        i,
        vec![],
        Payment {
            additional: bears
                .iter()
                .map(|b| AdditionalCost::Sacrifice(*b))
                .collect(),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let o = bf(&s, P0, &WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE);
    assert_eq!((s.power(o), s.toughness(o)), (Some(9), Some(7)));
    for k in [
        Keyword::Flying,
        Keyword::Lifelink,
        Keyword::Indestructible,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(o, k), "{k:?}");
    }
    assert!(!s.object(o).unwrap().tapped, "untapped after transforming");
}
