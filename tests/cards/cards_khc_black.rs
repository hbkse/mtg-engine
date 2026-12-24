//! Behaviour tests for the black Kaldheim Commander (KHC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Player `p` casts `card` from hand and the stack resolves.
fn play_out(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, targets, Payment::from_pool()))
}

/// Pact of the Serpent: "Choose a creature type. Target player draws X cards
/// and loses X life, where X is the number of creatures they control of the
/// chosen type."
#[test]
fn pact_of_the_serpent_counts_the_target_players_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PACT_OF_THE_SERPENT])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[ELVISH_WARRIOR, MOTHDUST_CHANGELING, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let pact = |target: PlayerId, kind: &str| {
        let s = play_out(&s, P0, &PACT_OF_THE_SERPENT, vec![Target::Player(target)]);
        let s = name(&s, P0, kind);
        (
            [s.player(P0).hand.len(), s.player(P1).hand.len()],
            [s.player(P0).life, s.player(P1).life],
        )
    };
    assert_eq!(pact(P1, "Elf"), ([0, 2], [20, 18]));
    assert_eq!(pact(P0, "Elf"), ([1, 0], [19, 20]));
    assert_eq!(pact(P0, "Giant"), ([0, 0], [20, 20]));
}

/// Ruthless Winnower: "At the beginning of each player's upkeep, that player
/// sacrifices a non-Elf creature of their choice."
#[test]
fn ruthless_winnower_culls_everyones_non_elves() {
    let upkeep = |player: PlayerId| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[RUTHLESS_WINNOWER, LLANOWAR_ELVES])
                .battlefield(P1, &[ELVISH_WARRIOR, HILL_GIANT, GRIZZLY_BEARS])
                .unknown_library(P0, 3)
                .unknown_library(P1, 3),
            player,
        )
    };
    let s = resolve_top(&upkeep(P1));
    let warrior = bf(&s, P1, &ELVISH_WARRIOR);
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![warrior],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&upkeep(P0));
    assert!(s.pending.is_none());
    assert_eq!(s.creatures_controlled_by(P0).len(), 2, "both are Elves");
}

/// Serpent's Soul-Jar: "Whenever an Elf you control dies, exile it"; "{T},
/// Pay 2 life: Until end of turn, you may cast a creature spell from among
/// cards exiled with this artifact."
#[test]
fn serpents_soul_jar_lets_one_elf_out() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(
            P0,
            &[
                SERPENTS_SOUL_JAR,
                LLANOWAR_ELVES,
                ELVISH_WARRIOR,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[ELVISH_ARCHERS])
        .exile(P0, &[GRIZZLY_BEARS])
        .build();
    let jar = bf(&s, P0, &SERPENTS_SOUL_JAR);
    let s = play_out(&s, P0, &WRATH_OF_GOD, vec![]);
    let elves = exiled(&s, &LLANOWAR_ELVES);
    let warrior = exiled(&s, &ELVISH_WARRIOR);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &ELVISH_ARCHERS).is_some());
    let try_it = |s: &GameState, card| cast_from(s, P0, card, vec![], Payment::from_pool());
    assert!(try_it(&s, elves).is_err(), "not without the ability");
    let i = ability_index(&s, jar, "Until end of turn");
    let s = resolve_top(&activate(&s, P0, jar, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(try_it(&s, bears).is_err(), "not exiled with the Soul-Jar");
    let before = s.player(P0).mana_pool.total();
    let s = resolve_top(&try_it(&s, warrior).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), before - 2, "it isn't free");
    assert!(s.find_on_battlefield(P0, &ELVISH_WARRIOR).is_some());
    assert!(try_it(&s, elves).is_err(), "one spell");
}

/// Serpent's Soul-Jar: the permission ends with the turn, and it follows the
/// creature spell's own timing.
#[test]
fn serpents_soul_jar_follows_normal_timing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER])
        .battlefield(P0, &[SERPENTS_SOUL_JAR, LLANOWAR_ELVES, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let jar = bf(&s, P0, &SERPENTS_SOUL_JAR);
    let forest = bf(&s, P0, &FOREST);
    let s = play_out(&s, P0, &MURDER, vec![Target::Object(elves)]);
    let i = ability_index(&s, jar, "Until end of turn");
    let s = resolve_top(&activate(&s, P0, jar, i, vec![], Payment::default()).unwrap());
    let elves = exiled(&s, &LLANOWAR_ELVES);
    let try_it = |s: &GameState| cast_from(s, P0, elves, vec![], Payment::tap(&[forest]));
    assert!(try_it(&s).is_ok());
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(try_it(&end).is_err(), "not at instant speed");
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    assert!(try_it(&g.s).is_err(), "until end of turn");
}
