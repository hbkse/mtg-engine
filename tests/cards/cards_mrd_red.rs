//! Behaviour tests for the red Mirrodin (MRD) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

#[test]
fn arc_slogger_exiles_ten_cards_or_cant() {
    let shoot = |library: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ARC_SLOGGER])
            .unknown_library(P0, library)
            .mana(P0, ManaType::Red, 1)
            .build();
        let slogger = s.find_on_battlefield(P0, &ARC_SLOGGER).unwrap();
        activate(
            &s,
            P0,
            slogger,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(shoot(9).is_err());
    let s = shoot(11).unwrap();
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(exiled_owned_by(&s, P0).len(), 10);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Fiery Gambit: each flip won adds to it, a flip lost undoes it all.
#[test]
fn fiery_gambit_pays_by_the_flips_won() {
    let flipping = |coins: &[bool], go_on: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FIERY_GAMBIT])
            .library(P0, &[FOREST; 12])
            .mana(P0, ManaType::Red, 3)
            .build();
        let giant = Target::Object(on(&s, P1, &HILL_GIANT));
        let mut s = go(&s, P0, &FIERY_GAMBIT, vec![giant]);
        let seed = (0..100_000u64)
            .find(|seed| {
                let mut r = rng::Rng::new(*seed);
                coins.iter().all(|won| (r.below(2) == 0) == *won)
            })
            .unwrap();
        s.rng = rng::Rng::new(seed);
        let mut s = resolve_top(&s);
        for _ in 0..go_on {
            s = option(&s, P0, 1);
        }
        if s.pending.is_some() {
            s = option(&s, P0, 0);
        }
        (
            has(&s, P1, &HILL_GIANT),
            s.player(P1).life,
            s.player(P0).hand.len(),
        )
    };
    assert_eq!(flipping(&[true], 0), (false, 20, 0));
    assert_eq!(flipping(&[true, true], 1), (false, 14, 0));
    assert_eq!(flipping(&[true, true, true], 2), (false, 14, 9));
    assert_eq!(flipping(&[true, true, false], 2), (true, 20, 0));
    assert_eq!(flipping(&[false], 0), (true, 20, 0));
}

/// Fractured Loyalty: whoever targets the creature takes it.
#[test]
fn fractured_loyalty_goes_to_who_asks() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &FRACTURED_LOYALTY, P1, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&go(&s, P0, &LIGHTNING_BOLT, vec![giant]));
    assert!(has(&s, P0, &HILL_GIANT));
}

/// Forge Armor and Grab the Reins look at what was sacrificed as it last was
/// on the battlefield.
#[test]
fn the_sacrificed_permanent_counts_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_INGOT, HILL_GIANT])
        .hand(P0, &[FORGE_ARMOR, GRAB_THE_REINS])
        .mana(P0, ManaType::Red, 9)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(on(&s, P0, &DARKSTEEL_INGOT))],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGE_ARMOR,
        vec![Target::Object(giant)],
        paid,
    ));
    assert_eq!(s.power(giant), Some(6));
    let at = vec![Target::Player(P1)];
    let s = cast_mode(&s, P0, &GRAB_THE_REINS, at, Payment::from_pool(), Some(1));
    assert_eq!(resolve_top(&s).player(P1).life, 14);
}

/// Confusion in the Ranks: what enters is swapped for something of its type
/// that another player controls.
#[test]
fn confusion_in_the_ranks_swaps_arrivals() {
    let s = Scenario::new()
        .battlefield(P0, &[CONFUSION_IN_THE_RANKS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&go(&s, P0, &GRIZZLY_BEARS, vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![giant]));
    assert!(has(&s, P0, &HILL_GIANT) && has(&s, P1, &GRIZZLY_BEARS));
}
