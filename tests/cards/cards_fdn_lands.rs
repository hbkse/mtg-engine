//! Behaviour tests for the land Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ALL_COLORS: [ManaType; 5] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
];

/// Plays `land` from hand and checks it entered tapped.
fn play_tapped(land: OracleId, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&land))
        .library(P0, library)
        .build();
    let s = play_land(&s, P0, &land);
    let id = s.find_on_battlefield(P0, &land).unwrap();
    assert!(
        s.object(id).unwrap().tapped,
        "{land}: this land enters tapped"
    );
    s
}

/// "{T}: Add {A} or {B}." — ability `ability` of an untapped `land` makes
/// exactly the two listed colors and nothing else.
fn taps_for_either(land: OracleId, ability: usize, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    for color in ALL_COLORS {
        let result = activate_for_mana(&s, P0, id, ability, Payment::from_pool(), color);
        if colors.contains(&color) {
            let next = result.unwrap_or_else(|e| panic!("{land} for {color:?}: {e}"));
            assert_eq!(next.player(P0).mana_pool.get(color), 1);
            assert_eq!(next.player(P0).mana_pool.total(), 1);
            assert!(next.object(id).unwrap().tapped);
        } else {
            assert!(result.is_err(), "{land} can't make {color:?}");
        }
    }
}

/// A gain land: "This land enters tapped. When this land enters, you gain 1
/// life. {T}: Add {A} or {B}."
fn gain_land(land: OracleId, colors: [ManaType; 2]) {
    let s = play_tapped(land.clone(), &[]);
    assert_eq!(s.stack.len(), 1, "the enters trigger is on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21, "you gain 1 life");
    taps_for_either(land, 2, colors);
}

/// A Temple: "This land enters tapped. When this land enters, scry 1.
/// {T}: Add {A} or {B}."
fn temple(land: OracleId, colors: [ManaType; 2]) {
    let s = play_tapped(land.clone(), &[FOREST, PLAINS]);
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 1, "scry 1 looks at one card"),
        other => panic!("expected scry 1, got {other:?}"),
    }
    let top = s.player(P0).library[0];
    let bottomed = choose(&s, P0, vec![top]);
    assert_eq!(
        bottomed.player(P0).library[1],
        top,
        "you may put it on the bottom"
    );
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.player(P0).library[0], top, "or leave it on top");
    taps_for_either(land, 2, colors);
}

/// A Guildgate: "Land — Gate. This land enters tapped. {T}: Add {A} or {B}."
fn guildgate(land: OracleId, colors: [ManaType; 2]) {
    let s = play_tapped(land.clone(), &[]);
    assert!(s.stack.is_empty(), "no enters trigger");
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.subtypes, vec!["Gate".to_string()], "it's a Gate");
    taps_for_either(land, 1, colors);
}

// ----- Gain lands -----------------------------------------------------------

#[test]
fn blossoming_sands() {
    gain_land(BLOSSOMING_SANDS, [ManaType::Green, ManaType::White]);
}

#[test]
fn dismal_backwater() {
    gain_land(DISMAL_BACKWATER, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn jungle_hollow() {
    gain_land(JUNGLE_HOLLOW, [ManaType::Black, ManaType::Green]);
}

#[test]
fn rugged_highlands() {
    gain_land(RUGGED_HIGHLANDS, [ManaType::Red, ManaType::Green]);
}

#[test]
fn scoured_barrens() {
    gain_land(SCOURED_BARRENS, [ManaType::White, ManaType::Black]);
}

#[test]
fn swiftwater_cliffs() {
    gain_land(SWIFTWATER_CLIFFS, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn thornwood_falls() {
    gain_land(THORNWOOD_FALLS, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn tranquil_cove() {
    gain_land(TRANQUIL_COVE, [ManaType::White, ManaType::Blue]);
}

#[test]
fn wind_scarred_crag() {
    gain_land(WIND_SCARRED_CRAG, [ManaType::Red, ManaType::White]);
}

// ----- Temples --------------------------------------------------------------

#[test]
fn temple_of_deceit() {
    temple(TEMPLE_OF_DECEIT, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn temple_of_enlightenment() {
    temple(TEMPLE_OF_ENLIGHTENMENT, [ManaType::White, ManaType::Blue]);
}

#[test]
fn temple_of_epiphany() {
    temple(TEMPLE_OF_EPIPHANY, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn temple_of_malady() {
    temple(TEMPLE_OF_MALADY, [ManaType::Black, ManaType::Green]);
}

#[test]
fn temple_of_malice() {
    temple(TEMPLE_OF_MALICE, [ManaType::Black, ManaType::Red]);
}

#[test]
fn temple_of_mystery() {
    temple(TEMPLE_OF_MYSTERY, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn temple_of_plenty() {
    temple(TEMPLE_OF_PLENTY, [ManaType::Green, ManaType::White]);
}

#[test]
fn temple_of_silence() {
    temple(TEMPLE_OF_SILENCE, [ManaType::White, ManaType::Black]);
}

#[test]
fn temple_of_triumph() {
    temple(TEMPLE_OF_TRIUMPH, [ManaType::Red, ManaType::White]);
}

// ----- Guildgates -----------------------------------------------------------

#[test]
fn azorius_guildgate() {
    guildgate(AZORIUS_GUILDGATE, [ManaType::White, ManaType::Blue]);
}

#[test]
fn boros_guildgate() {
    guildgate(BOROS_GUILDGATE, [ManaType::Red, ManaType::White]);
}

#[test]
fn dimir_guildgate() {
    guildgate(DIMIR_GUILDGATE, [ManaType::Blue, ManaType::Black]);
}

#[test]
fn golgari_guildgate() {
    guildgate(GOLGARI_GUILDGATE, [ManaType::Black, ManaType::Green]);
}

#[test]
fn gruul_guildgate() {
    guildgate(GRUUL_GUILDGATE, [ManaType::Red, ManaType::Green]);
}

#[test]
fn izzet_guildgate() {
    guildgate(IZZET_GUILDGATE, [ManaType::Blue, ManaType::Red]);
}

#[test]
fn orzhov_guildgate() {
    guildgate(ORZHOV_GUILDGATE, [ManaType::White, ManaType::Black]);
}

#[test]
fn rakdos_guildgate() {
    guildgate(RAKDOS_GUILDGATE, [ManaType::Black, ManaType::Red]);
}

#[test]
fn selesnya_guildgate() {
    guildgate(SELESNYA_GUILDGATE, [ManaType::Green, ManaType::White]);
}

#[test]
fn simic_guildgate() {
    guildgate(SIMIC_GUILDGATE, [ManaType::Green, ManaType::Blue]);
}

// ----- Utility lands --------------------------------------------------------

/// Taps ability `ability` of `land` and checks it made exactly {C}.
fn taps_for_colorless(land: OracleId, ability: usize) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let s = activate(&s, P0, id, ability, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn cryptic_caves() {
    // {T}: Add {C}. {1}, {T}, Sacrifice this land: Draw a card. Activate
    // only if you control five or more lands.
    taps_for_colorless(CRYPTIC_CAVES, 0);
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTIC_CAVES, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[PLAINS])
        .build();
    let caves = s.find_on_battlefield(P0, &CRYPTIC_CAVES).unwrap();
    let forest = s.find_all_on_battlefield(P0, &FOREST)[0];
    let s = activate(&s, P0, caves, 1, vec![], Payment::tap(&[forest])).unwrap();
    assert!(s.object(caves).is_none(), "sacrificed as a cost");
    assert!(s.find_in_graveyard(P0, &CRYPTIC_CAVES).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");

    // With only four lands, it can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTIC_CAVES, FOREST, FOREST, FOREST])
        .library(P0, &[PLAINS])
        .build();
    let caves = s.find_on_battlefield(P0, &CRYPTIC_CAVES).unwrap();
    let forest = s.find_all_on_battlefield(P0, &FOREST)[0];
    assert!(activate(&s, P0, caves, 1, vec![], Payment::tap(&[forest])).is_err());
}

#[test]
fn demolition_field() {
    // {T}: Add {C}. {2}, {T}, Sacrifice this land: Destroy target nonbasic
    // land an opponent controls. That land's controller may search their
    // library for a basic land card, put it onto the battlefield, then
    // shuffle. You may search your library for a basic land card, put it
    // onto the battlefield, then shuffle.
    taps_for_colorless(DEMOLITION_FIELD, 0);
    let s = Scenario::new()
        .battlefield(P0, &[DEMOLITION_FIELD, FOREST, FOREST])
        .battlefield(P1, &[CRYPTIC_CAVES, MOUNTAIN])
        .library(P0, &[PLAINS])
        .library(P1, &[ISLAND])
        .build();
    let field = s.find_on_battlefield(P0, &DEMOLITION_FIELD).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let caves = s.find_on_battlefield(P1, &CRYPTIC_CAVES).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();

    // A basic land isn't a legal target.
    assert!(
        activate(
            &s,
            P0,
            field,
            1,
            vec![Target::Object(mountain)],
            Payment::tap(&forests)
        )
        .is_err()
    );
    // Nor is a nonbasic land you control.
    assert!(
        activate(
            &s,
            P0,
            field,
            1,
            vec![Target::Object(field)],
            Payment::tap(&forests)
        )
        .is_err()
    );

    let s = activate(
        &s,
        P0,
        field,
        1,
        vec![Target::Object(caves)],
        Payment::tap(&forests),
    )
    .unwrap();
    assert!(s.object(field).is_none(), "sacrificed as a cost");
    let s = resolve_top(&s);
    assert!(s.object(caves).is_none(), "the nonbasic land is destroyed");
    assert!(s.find_in_graveyard(P1, &CRYPTIC_CAVES).is_some());

    // That land's controller may search first: they choose to.
    let s = option(&s, P1, 1);
    let island = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(*player, P1);
            candidates[0]
        }
        other => panic!("expected the opponent's search, got {other:?}"),
    };
    let s = choose(&s, P1, vec![island]);
    let found = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        !s.object(found).unwrap().tapped,
        "put onto the battlefield untapped"
    );

    // Then you may search too; declining is no search at all.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(
        !declined
            .history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Searched { player, .. } if *player == P0))
    );
    let s = option(&s, P0, 1);
    let plains = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(*player, P0);
            candidates[0]
        }
        other => panic!("expected your search, got {other:?}"),
    };
    let s = choose(&s, P0, vec![plains]);
    let found = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(!s.object(found).unwrap().tapped);
}

#[test]
fn mazes_end() {
    // This land enters tapped. {T}: Add {C}. {3}, {T}, Return this land to
    // its owner's hand: Search your library for a Gate card, put it onto the
    // battlefield, then shuffle. If you control ten or more Gates with
    // different names, you win the game.
    let s = play_tapped(MAZES_END, &[]);
    assert!(s.stack.is_empty());
    taps_for_colorless(MAZES_END, 1);

    // Fetch a Gate: the maze returns to hand and the Gate enters (tapped,
    // by its own ability). Nine Gates isn't enough to win.
    let s = Scenario::new()
        .battlefield(P0, &[MAZES_END, AZORIUS_GUILDGATE])
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST, BOROS_GUILDGATE])
        .build();
    let maze = s.find_on_battlefield(P0, &MAZES_END).unwrap();
    let s = activate(&s, P0, maze, 2, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_in_hand(P0, &MAZES_END).is_some(),
        "returned to hand as a cost"
    );
    let s = resolve_top(&s);
    let (candidates, gate) = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => (
            candidates.clone(),
            *candidates
                .iter()
                .find(|c| s.object(**c).unwrap().card.oracle_id == Some(BOROS_GUILDGATE))
                .unwrap(),
        ),
        other => panic!("expected the Gate search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only Gate cards can be found");
    let s = choose(&s, P0, vec![gate]);
    let boros = s.find_on_battlefield(P0, &BOROS_GUILDGATE).unwrap();
    assert!(s.object(boros).unwrap().tapped);
    assert_eq!(s.status, GameStatus::InProgress);

    // Nine different Gates on the battlefield plus the tenth fetched: win.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MAZES_END,
                AZORIUS_GUILDGATE,
                BOROS_GUILDGATE,
                DIMIR_GUILDGATE,
                GOLGARI_GUILDGATE,
                GRUUL_GUILDGATE,
                IZZET_GUILDGATE,
                ORZHOV_GUILDGATE,
                RAKDOS_GUILDGATE,
                SELESNYA_GUILDGATE,
                // A second copy of a name doesn't count twice.
                SELESNYA_GUILDGATE,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[SIMIC_GUILDGATE])
        .build();
    let maze = s.find_on_battlefield(P0, &MAZES_END).unwrap();
    let s = activate(&s, P0, maze, 2, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let simic = s.player(P0).library[0];
    let s = choose(&s, P0, vec![simic]);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

#[test]
fn mazes_end_nine_names_do_not_win() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MAZES_END,
                AZORIUS_GUILDGATE,
                BOROS_GUILDGATE,
                DIMIR_GUILDGATE,
                GOLGARI_GUILDGATE,
                GRUUL_GUILDGATE,
                IZZET_GUILDGATE,
                ORZHOV_GUILDGATE,
                RAKDOS_GUILDGATE,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[RAKDOS_GUILDGATE])
        .build();
    let maze = s.find_on_battlefield(P0, &MAZES_END).unwrap();
    let s = activate(&s, P0, maze, 2, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let gate = s.player(P0).library[0];
    let s = choose(&s, P0, vec![gate]);
    assert_eq!(
        s.status,
        GameStatus::InProgress,
        "nine Gates but only eight names"
    );
}
