//! Behaviour tests for the Khans of Tarkir (KTK) lands: the five fetch lands
//! and Tomb of the Spirit Dragon.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// A fetch land: {T}, pay 1 life, sacrifice: fetch a land of either type
/// (and nothing else), untapped.
#[test]
fn fetch_lands_find_either_basic_type_untapped() {
    for (fetch, a, b, other) in [
        (BLOODSTAINED_MIRE, SWAMP, MOUNTAIN, FOREST),
        (FLOODED_STRAND, PLAINS, ISLAND, SWAMP),
        (POLLUTED_DELTA, ISLAND, SWAMP, PLAINS),
        (WINDSWEPT_HEATH, FOREST, PLAINS, ISLAND),
        (WOODED_FOOTHILLS, MOUNTAIN, FOREST, SWAMP),
    ] {
        for pick in [a.clone(), b.clone()] {
            let s = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&fetch))
                .library(P0, &[a.clone(), b.clone(), other.clone()])
                .build();
            let land = bf(&s, P0, &fetch);
            let s = resolve_top(&activate(&s, P0, land, 0, vec![], Payment::default()).unwrap());
            assert_eq!(s.player(P0).life, 19, "{fetch}: pay 1 life");
            assert!(s.find_on_battlefield(P0, &fetch).is_none(), "sacrificed");
            let candidates = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseObjects { candidates, .. },
                    ..
                })
                | Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => candidates.clone(),
                other => panic!("expected the search choice, got {other:?}"),
            };
            assert_eq!(candidates.len(), 2, "only the two named types");
            let chosen = find_in_library(&s, P0, &pick).unwrap();
            let s = choose(&s, P0, vec![chosen]);
            let fetched = bf(&s, P0, &pick);
            assert!(!s.object(fetched).unwrap().tapped);
            assert!(find_in_library(&s, P0, &other).is_some());
        }
    }
}

/// Fetch lands need the land untapped (the cost taps it) and a life to pay.
#[test]
fn fetch_land_can_not_be_used_tapped_or_at_zero_life() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FLOODED_STRAND])
        .library(P0, &[ISLAND])
        .build();
    let land = bf(&s, P0, &FLOODED_STRAND);
    assert!(activate(&s, P0, land, 0, vec![], Payment::default()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[FLOODED_STRAND])
        .library(P0, &[ISLAND])
        .life(P0, 0)
        .build();
    let land = bf(&s, P0, &FLOODED_STRAND);
    let _ = activate(&s, P0, land, 0, vec![], Payment::default());
}

/// A fetch land with nothing to find still sacrifices and costs the life.
#[test]
fn fetch_land_with_no_target_in_the_library_still_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDSWEPT_HEATH])
        .library(P0, &[ISLAND, SWAMP])
        .build();
    let land = bf(&s, P0, &WINDSWEPT_HEATH);
    let s = resolve_top(&activate(&s, P0, land, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield(P0, &WINDSWEPT_HEATH).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Tomb of the Spirit Dragon: {T}: Add {C}; {2}, {T}: gain 1 life for each
/// colorless creature you control, counted as the ability resolves (face-down
/// creatures are colorless, ruling).
#[test]
fn tomb_of_the_spirit_dragon_gains_life_for_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMB_OF_THE_SPIRIT_DRAGON])
        .build();
    let tomb = bf(&s, P0, &TOMB_OF_THE_SPIRIT_DRAGON);
    let s = activate(&s, P0, tomb, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TOMB_OF_THE_SPIRIT_DRAGON,
                GRIZZLY_BEARS,
                WITNESS_OF_THE_AGES,
            ],
        )
        .hand(P0, &[SAGU_MAULER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let tomb = bf(&s, P0, &TOMB_OF_THE_SPIRIT_DRAGON);
    // A face-down creature also counts: cast Sagu Mauler face down first.
    let id = s.find_in_hand(P0, &SAGU_MAULER).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(&s, GameAction::cast(P0, id).payment(morph).build()));
    let s = resolve_top(&activate(&s, P0, tomb, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22, "Witness and the face-down creature");
}
