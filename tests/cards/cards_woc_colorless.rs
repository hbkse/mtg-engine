//! Behaviour tests for the colorless Wilds of Eldraine Commander (WOC) cards,
//! each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0 has resolved a Throne of Eldraine choosing green, with `lands` and
/// `hand`.
fn green_throne(lands: &[OracleId], hand: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, lands)
        .hand(P0, &[THRONE_OF_ELDRAINE])
        .hand(P0, hand)
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRONE_OF_ELDRAINE,
        vec![],
        Payment::from_pool(),
    ));
    // White, blue, black, red, green.
    let s = option(&s, P0, 4);
    let throne = bf(&s, P0, &THRONE_OF_ELDRAINE);
    (s, throne)
}

/// Throne of Eldraine: "{T}: Add four mana of the chosen color. Spend this
/// mana only to cast monocolored spells of that color."
#[test]
fn throne_of_eldraine_mana_casts_monocolored_spells_of_the_color() {
    let (s, throne) = green_throne(&[PLAINS], &[GRIZZLY_BEARS, SOL_RING, HILL_GIANT, WATCHWOLF]);
    let i = s
        .abilities_of(throne)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate(&s, P0, throne, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 4);
    let cast = |card: &OracleId| {
        let mut paid = Payment::from_pool();
        if *card == WATCHWOLF {
            paid = Payment {
                pool: paid.pool,
                ..Payment::tap(&[bf(&s, P0, &PLAINS)])
            };
        }
        try_cast(&s, P0, card, vec![], paid)
    };
    let after = cast(&GRIZZLY_BEARS).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 2);
    assert!(cast(&SOL_RING).is_err(), "colorless");
    assert!(cast(&HILL_GIANT).is_err(), "red");
    assert!(cast(&WATCHWOLF).is_err(), "green, but multicolored");
}

/// "{3}, {T}: Draw two cards. Spend only mana of the chosen color to activate
/// this ability."
#[test]
fn throne_of_eldraine_draws_for_mana_of_the_color() {
    let (s, throne) = green_throne(&[FOREST, FOREST, FOREST, MOUNTAIN], &[]);
    let i = ability_index(&s, throne, "Draw two cards");
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let draw = |lands: &[ObjectId]| activate(&s, P0, throne, i, vec![], Payment::tap(lands));
    assert!(draw(&[forests[0], forests[1], mountain]).is_err());
    let s = draw(&forests).unwrap();
    assert!(s.object(throne).unwrap().tapped);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 2);
}
