//! Behaviour tests for the cards of The Noble Serpent Commander deck: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

#[test]
fn the_noble_serpent_returns_a_sea_monster() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_NOBLE_SERPENT])
        .graveyard(P0, &[GRIZZLY_BEARS, SEA_SERPENT, KRAKEN_HATCHLING])
        .graveyard(P1, &[SEA_SERPENT])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SEA_SERPENT).unwrap();
    for refused in [bears, theirs] {
        let pick = GameAction::ChooseTargets {
            player: P0,
            targets: obj(refused),
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    for card in [SEA_SERPENT, KRAKEN_HATCHLING] {
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, obj(id)));
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
}

/// Rules 702.119a-c: Sea Serpent for its mana cost {5}{U} less Hill Giant's
/// 4, and it emerged; one cast for its mana cost didn't.
#[test]
fn xeketh_gives_sea_monsters_emerge() {
    let s = Scenario::new()
        .battlefield(P0, &[XEKETH_REVENIST_FAITHFUL, HILL_GIANT, ISLAND])
        .hand(P0, &[SEA_SERPENT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 9)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let emerging = || Payment {
        alternative: Some(AlternativeCost::Emerge),
        additional: vec![AdditionalCost::Emerge(giant)],
        ..Payment::from_pool()
    };
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], emerging()).is_err());
    let emerged = cast(&s, P0, &SEA_SERPENT, vec![], emerging());
    assert_eq!(emerged.player(P0).mana_pool.total(), 4);
    let emerged = resolve_top(&emerged);
    assert_eq!(emerged.stack.len(), 1);
    let emerged = resolve_top(&emerged);
    assert!(emerged.pending.is_some(), "discards a card");
    assert_eq!(emerged.player(P0).hand.len(), 3);

    let paid = resolve_top(&cast(&s, P0, &SEA_SERPENT, vec![], Payment::from_pool()));
    assert!(paid.stack.is_empty());
}

/// The Noble Serpent: four cards milled at its owner's first upkeep, from
/// the command zone alone, and at no later one.
#[test]
fn the_noble_serpent_mills_at_your_first_upkeep() {
    let position = |s: Scenario| {
        s.active_player(P1)
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build()
    };
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
        })
    };
    let s = upkeep(&position(
        Scenario::new().command_zone(P0, &[THE_NOBLE_SERPENT]),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    // The turns after next, whose first upkeep is no longer last turn's.
    let mut s = s;
    for _ in 0..2 {
        let drawn = advance_until(&s, |s| s.turn.step == Step::End);
        s = upkeep(&drawn);
        assert!(s.stack.is_empty(), "turn {}", s.turn.number);
    }
    let s = upkeep(&position(
        Scenario::new().battlefield(P0, &[THE_NOBLE_SERPENT]),
    ));
    assert!(s.stack.is_empty());
}
