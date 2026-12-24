//! Behaviour tests for the lands of Outlaws of Thunder Junction Commander
//! (OTC), each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cactus Preserve enters tapped, and its mana is any type a land you control
/// could produce: not only a color, and never a color only an opponent's land
/// makes.
#[test]
fn cactus_preserve_adds_a_type_your_lands_could_produce() {
    let s = Scenario::new()
        .hand(P0, &[CACTUS_PRESERVE])
        .battlefield(P0, &[ISLAND, WASTES])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &CACTUS_PRESERVE);
    assert!(s.object(bf(&s, P0, &CACTUS_PRESERVE)).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[CACTUS_PRESERVE, ISLAND, WASTES])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let preserve = bf(&s, P0, &CACTUS_PRESERVE);
    assert!(s.characteristics(preserve).unwrap().has_subtype("Desert"));
    let tap = |mana| activate_for_mana(&s, P0, preserve, 1, Payment::default(), mana);
    assert!(tap(ManaType::Blue).is_ok());
    assert!(tap(ManaType::Colorless).is_ok());
    assert!(tap(ManaType::Red).is_err());
}

/// A cost or a condition on the other land's ability doesn't matter (the
/// ruling: Spire of Industry with no artifact, tapped).
#[test]
fn cactus_preserve_ignores_costs_and_conditions() {
    let s = Scenario::new()
        .battlefield(P0, &[CACTUS_PRESERVE])
        .battlefield_tapped(P0, &[SPIRE_OF_INDUSTRY])
        .build();
    let preserve = bf(&s, P0, &CACTUS_PRESERVE);
    let s = activate_for_mana(&s, P0, preserve, 1, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// "{3}: Until end of turn, this land becomes an X/X green Plant creature
/// with reach": with no commander, X is 0. Coat of Arms keeps it alive beside
/// other Plants, so what it became can be seen, and its end.
#[test]
fn cactus_preserve_becomes_a_plant_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CACTUS_PRESERVE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &CACTUS_PRESERVE, "becomes", vec![]).unwrap());
    assert!(
        s.find_in_graveyard(P0, &CACTUS_PRESERVE).is_some(),
        "a 0/0 creature"
    );

    let s = Scenario::new()
        .battlefield(P0, &[CACTUS_PRESERVE, COAT_OF_ARMS, WALL_OF_BLOSSOMS])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P1, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &CACTUS_PRESERVE, "becomes", vec![]).unwrap());
    let preserve = bf(&s, P0, &CACTUS_PRESERVE);
    assert_eq!(pt(&s, preserve), (1, 1));
    let c = s.characteristics(preserve).unwrap();
    assert!(c.has_type(CardType::Land) && c.is_creature());
    assert!(c.has_subtype("Desert") && c.has_subtype("Plant"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(s.has_keyword(preserve, Keyword::Reach));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(preserve));
}
