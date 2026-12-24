//! Behaviour tests for the green cards of Dominaria United Commander (DMC),
//! Greensleeves, Maro-Sorcerer (home set PLST) included.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents `player` controls with this name.
fn called(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name.trim_end_matches(" Token") == name)
        })
        .map(|o| o.id)
        .collect()
}

/// Baru: Wurms get +2/+2 and trample; his ability costs {X} less, never
/// less than {G}.
#[test]
fn baru_costs_less_with_a_big_wurm() {
    let board = |cards: &[OracleId], generic: u32| {
        Scenario::new()
            .battlefield(P0, cards)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build()
    };
    let make = |s: &GameState| use_ability(s, P0, &BARU_WURMSPEAKER, "4/4 green Wurm", vec![]);
    assert!(make(&board(&[BARU_WURMSPEAKER], 6)).is_err());
    let s = resolve_top(&make(&board(&[BARU_WURMSPEAKER], 7)).unwrap());
    let wurm = called(&s, P0, "Wurm")[0];
    assert_eq!(pt(&s, wurm), (6, 6));
    assert!(s.has_keyword(wurm, Keyword::Trample));
    // Craw Wurm is 8/6: only {G} is left.
    let s = board(&[BARU_WURMSPEAKER, CRAW_WURM], 0);
    assert_eq!(
        called(&resolve_top(&make(&s).unwrap()), P0, "Wurm").len(),
        1
    );
    let s = Scenario::new()
        .battlefield(P0, &[BARU_WURMSPEAKER, CRAW_WURM])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(make(&s).is_err());
}

/// Fallaji Wayfarer is all colors in the hand and the library too, so it
/// has convoke itself while another one is out; a one-color spell doesn't.
#[test]
fn fallaji_wayfarer_convokes_multicolored_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FALLAJI_WAYFARER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[WATCHWOLF, FALLAJI_WAYFARER, GRIZZLY_BEARS])
        .build();
    let mine = s.permanents_controlled_by(P0);
    let convoke = |n: usize| Payment {
        additional: vec![AdditionalCost::Convoke(mine[..n].to_vec())],
        ..Payment::default()
    };
    let in_hand = s.find_in_hand(P0, &FALLAJI_WAYFARER).unwrap();
    assert_eq!(s.characteristics(in_hand).unwrap().colors.len(), 5);
    // {G}{W}: the bears' green and the Wayfarer's white.
    assert!(try_cast(&s, P0, &WATCHWOLF, vec![], convoke(2)).is_ok());
    assert!(try_cast(&s, P0, &FALLAJI_WAYFARER, vec![], convoke(3)).is_ok());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], convoke(2)).is_err());
}

/// Greensleeves: as big as your lands are many, a Badger for each that
/// enters, and out of reach of Wizards and planeswalkers.
#[test]
fn greensleeves_counts_lands_and_calls_badgers() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST, FOREST, GREENSLEEVES_MARO_SORCERER])
        .battlefield(P1, &[PRODIGAL_SORCERER, HILL_GIANT])
        .hand(P0, &[FOREST])
        .active_player(P0)
        .build();
    let maro = bf(&s, P0, &GREENSLEEVES_MARO_SORCERER);
    assert_eq!(pt(&s, maro), (2, 2));
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(pt(&s, maro), (3, 3));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, called(&s, P0, "Badger")[0]), (3, 3));
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let s = act(&s, GameAction::pass(P0));
    let ping = |t| activate(&s, P1, tim, 0, vec![Target::Object(t)], Payment::default());
    assert!(ping(maro).is_err());
    assert!(ping(called(&s, P0, "Badger")[0]).is_ok());
}
