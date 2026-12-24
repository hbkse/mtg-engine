//! Behaviour tests for the colorless Commander 2011 (CMD) cards and its
//! land: each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Acorn Catapult: 1 damage, and the target's controller, or the target
/// player, gets the Squirrel.
#[test]
fn acorn_catapult_pays_for_its_damage_with_a_squirrel() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ACORN_CATAPULT, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .build();
    let shoot = |target: Target| {
        resolve_top(&use_ability(&s, P0, &ACORN_CATAPULT, "Squirrel", vec![target]).unwrap())
    };
    let squirrels = |s: &GameState| [P0, P1].map(|p| s.permanents_controlled_by(p).len());
    let face = shoot(Target::Player(P1));
    assert_eq!(face.player(P1).life, 19);
    assert_eq!(squirrels(&face), [2, 3]);
    let me = shoot(Target::Player(P0));
    assert_eq!(squirrels(&me), [3, 2]);
    let giant = shoot(Target::Object(bf(&s, P1, &HILL_GIANT)));
    assert_eq!(squirrels(&giant), [2, 3]);
    // Lethal damage: the creature's controller still gets one.
    let elves = shoot(Target::Object(bf(&s, P1, &LLANOWAR_ELVES)));
    assert!(elves.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert_eq!(squirrels(&elves), [2, 2]);
}

/// Champion's Helm: +2/+2, and hexproof only on a legendary creature.
#[test]
fn champions_helm_protects_a_legend() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHAMPIONS_HELM, GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA])
        .build();
    let equip = |on: &OracleId| {
        let it = bf(&s, P0, on);
        let s = use_ability(&s, P0, &CHAMPIONS_HELM, "Equip", vec![Target::Object(it)]).unwrap();
        (resolve_top(&s), it)
    };
    let (s1, bears) = equip(&GRIZZLY_BEARS);
    assert_eq!(pt(&s1, bears), (4, 4));
    assert!(!s1.has_keyword(bears, Keyword::Hexproof));
    let (s2, hound) = equip(&ISAMARU_HOUND_OF_KONDA);
    assert_eq!(pt(&s2, hound), (4, 4));
    assert!(s2.has_keyword(hound, Keyword::Hexproof));
}

/// Homeward Path: every creature goes back to its owner, whatever took it;
/// other permanents stay.
#[test]
fn homeward_path_sends_creatures_home() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HARMLESS_OFFERING, HARMLESS_OFFERING])
        .battlefield(P0, &[HOMEWARD_PATH, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CONTROL_MAGIC, P1, &HILL_GIANT)
        .build();
    let (bears, ring) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SOL_RING));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = give_away(&give_away(&s, P0, bears), P0, ring);
    let s = resolve_top(&use_ability(&s, P0, &HOMEWARD_PATH, "Each player", vec![]).unwrap());
    let controller = |id| s.object(id).unwrap().controller;
    assert_eq!(
        (controller(bears), controller(giant), controller(ring)),
        (P0, P1, P1)
    );
}
