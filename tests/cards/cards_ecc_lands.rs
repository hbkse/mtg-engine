//! Behaviour tests for the Lorwyn Eclipsed Commander (ECC) land cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Abundant Countryside: "{T}: Add one mana of any color. Spend this mana
/// only to cast a creature spell."
#[test]
fn abundant_countrysides_colored_mana_casts_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNDANT_COUNTRYSIDE])
        .hand(P0, &[LIGHTNING_BOLT, MOGG_FANATIC])
        .build();
    let land = bf(&s, P0, &ABUNDANT_COUNTRYSIDE);
    let s = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::Red).unwrap();
    let bolt = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(bolt.is_err());
    assert!(try_cast(&s, P0, &MOGG_FANATIC, vec![], Payment::from_pool()).is_ok());
}

/// Abundant Countryside: "{6}, {T}: Create a 1/1 colorless Shapeshifter
/// creature token with changeling."
#[test]
fn abundant_countryside_makes_a_shapeshifter() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNDANT_COUNTRYSIDE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let land = bf(&s, P0, &ABUNDANT_COUNTRYSIDE);
    let i = ability_index(&s, land, "Shapeshifter");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, token), (1, 1));
    assert!(s.characteristics(token).unwrap().has_subtype("Goblin"));
}

/// Rain-Slicked Copse: "This land enters tapped"; "Cycling {2}".
#[test]
fn rain_slicked_copse_enters_tapped_or_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RAIN_SLICKED_COPSE])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 2)
        .build();
    let played = play_land(&s, P0, &RAIN_SLICKED_COPSE);
    let land = bf(&played, P0, &RAIN_SLICKED_COPSE);
    assert!(played.object(land).unwrap().tapped);
    let cycled = resolve_stack(&cycle(&s, P0, &RAIN_SLICKED_COPSE));
    assert!(cycled.find_in_graveyard(P0, &RAIN_SLICKED_COPSE).is_some());
    assert_eq!(cycled.player(P0).hand.len(), 1);
}

/// Sodden Verdure: "This land enters tapped unless you control two or more
/// basic lands."
#[test]
fn sodden_verdure_wants_two_basic_lands() {
    let tapped = |yours: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[SODDEN_VERDURE])
            .battlefield(P0, yours)
            .battlefield(P1, &[FOREST, FOREST])
            .build();
        let s = play_land(&s, P0, &SODDEN_VERDURE);
        s.object(bf(&s, P0, &SODDEN_VERDURE)).unwrap().tapped
    };
    assert!(tapped(&[FOREST]));
    assert!(tapped(&[FOREST, RAIN_SLICKED_COPSE]), "not a basic land");
    assert!(!tapped(&[FOREST, ISLAND]));
}
