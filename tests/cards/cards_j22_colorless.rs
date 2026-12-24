//! Jumpstart 2022 (J22) colorless cards, and Planar Atlas, whose file is in
//! The List's.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dutiful Replicator: pay {1}, then a copy of a token you control; its own
/// copies and nontokens aren't targets, and declining makes nothing.
#[test]
fn dutiful_replicator_copies_a_token() {
    // A copy of the card has the card's name.
    let mut replica =
        CardDefinition::creature_token("Dutiful Replicator", &[], &["Assembly-Worker"], 3, 2);
    replica.name = "Dutiful Replicator".into();
    let s = pool_for(Scenario::new(), P0, "{3}{1}")
        .hand(P0, &[DUTIFUL_REPLICATOR])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(
            P0,
            CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 1, 1),
        )
        .permanent(P0, replica)
        .permanent(
            P1,
            CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 1, 1),
        )
        .build();
    let named = |s: &GameState, p: PlayerId, name: &str| -> Vec<ObjectId> {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == name)
            .collect()
    };
    let replicas = named(&s, P0, "Dutiful Replicator");
    let theirs = named(&s, P1, "Saproling Token")[0];
    let bear = bf(&s, P0, &BEAR_CUB);
    let asked = resolve_top(&play(&s, P0, &DUTIFUL_REPLICATOR, vec![]));
    let declined = pay(&asked, P0, None);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    for no in [replicas[0], theirs, bear] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(no)],
        };
        assert!(apply(&paid, a, &ApplyFlags::NONE).is_err());
    }
    let saproling = named(&paid, P0, "Saproling Token")[0];
    let s = if paid.pending.is_some() {
        choose_targets(&paid, P0, vec![Target::Object(saproling)])
    } else {
        paid
    };
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Saproling Token").len(), 2);
}

/// Infernal Idol: {B}, or sacrificed to draw two cards and lose 2 life.
#[test]
fn infernal_idol_draws_two() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{B}")
        .battlefield(P0, &[INFERNAL_IDOL])
        .unknown_library(P0, 5)
        .build();
    let idol = bf(&s, P0, &INFERNAL_IDOL);
    let mana = activate(&s, P0, idol, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Black), 3);
    let s = use_ability(&s, P0, &INFERNAL_IDOL, "Sacrifice", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &INFERNAL_IDOL).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Instruments of War, cast with flash: creatures you control of the type
/// chosen get +1/+1.
#[test]
fn instruments_of_war_rallies_a_type() {
    let s = pool_for(Scenario::new(), P0, "{4}")
        .step(Step::Upkeep)
        .hand(P0, &[INSTRUMENTS_OF_WAR])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = play(&s, P0, &INSTRUMENTS_OF_WAR, vec![]);
    let s = name(&s, P0, "Bear");
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &BEAR_CUB)), (2, 2));
}

/// Planar Atlas enters tapped; you may look at four cards, putting a land on
/// top and the rest on the bottom, or not look at all.
#[test]
fn planar_atlas_finds_a_land() {
    let s = pool_for(Scenario::new(), P0, "{2}")
        .hand(P0, &[PLANAR_ATLAS])
        .library(
            P0,
            &[BEAR_CUB, ISLAND, MUTAVAULT, HILL_GIANT, SWAMP, PLAINS],
        )
        .build();
    let asked = resolve_top(&play(&s, P0, &PLANAR_ATLAS, vec![]));
    assert!(asked.object(bf(&asked, P0, &PLANAR_ATLAS)).unwrap().tapped);
    let declined = option(&asked, P0, 0);
    assert_eq!(declined.player(P0).library, s.player(P0).library);

    let looking = option(&asked, P0, 1);
    let vault = find_in_library(&looking, P0, &MUTAVAULT).unwrap();
    let bear = find_in_library(&looking, P0, &BEAR_CUB).unwrap();
    let swamp = find_in_library(&looking, P0, &SWAMP).unwrap();
    for no in [bear, swamp] {
        let a = GameAction::ChooseObjects {
            player: P0,
            objects: vec![no],
        };
        assert!(apply(&looking, a, &ApplyFlags::NONE).is_err());
    }
    let found = choose(&looking, P0, vec![vault]);
    let library = &found.player(P0).library;
    assert_eq!(library.len(), 6);
    assert_eq!(library[0], find_in_library(&found, P0, &MUTAVAULT).unwrap());
    assert_eq!(library[1], find_in_library(&found, P0, &SWAMP).unwrap());
    assert_eq!(library[2], find_in_library(&found, P0, &PLAINS).unwrap());

    let none = choose(&looking, P0, vec![]);
    let library = &none.player(P0).library;
    assert_eq!(library[0], find_in_library(&none, P0, &SWAMP).unwrap());
}
