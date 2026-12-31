//! Behaviour tests for the colorless Apocalypse (APC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Emblazoned Golem: the kicker's X is colored mana, one of each color at
/// most; it enters with X +1/+1 counters.
#[test]
fn costs_emblazoned_golem_enters_with_x_counters() {
    let run = |mana: &[(ManaType, u32)], payment: Payment, x: u32| {
        let mut sc = Scenario::new().hand(P0, &[EMBLAZONED_GOLEM]);
        for (kind, n) in mana {
            sc = sc.mana(P0, *kind, *n);
        }
        let s = sc.build();
        let card = s.find_in_hand(P0, &EMBLAZONED_GOLEM).unwrap();
        let action = GameAction::cast(P0, card).x(x).payment(payment).build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| {
            let s = resolve_top(&s);
            let golem = s.find_on_battlefield(P0, &EMBLAZONED_GOLEM).unwrap();
            s.characteristics(golem).unwrap().power.unwrap()
        })
    };
    use ManaType::*;
    let mana = [(Red, 2), (Green, 2), (Blue, 1)];
    assert_eq!(run(&mana, Payment::from_pool(), 0), Ok(1));
    assert_eq!(run(&mana, kicked(&[]), 3), Ok(4));
    assert!(run(&[(Red, 3), (Green, 2)], kicked(&[]), 3).is_err());
    assert!(run(&[(Red, 2), (Colorless, 1)], kicked(&[]), 2).is_err());
    assert!(
        run(&mana, Payment::from_pool(), 2).is_err(),
        "no X unkicked"
    );
}

// ----- Dragon Arch -----

/// Only a multicolored creature card can be put onto the battlefield, and
/// declining is allowed.
#[test]
fn dragon_arch_puts_only_a_multicolored_creature() {
    let s = pool_for(Scenario::new(), P0, "{2}")
        .battlefield(P0, &[DRAGON_ARCH])
        .hand(P0, &[GRIZZLY_BEARS, LLANOWAR_DEAD, VINDICATE])
        .build();
    let arch = s.find_on_battlefield(P0, &DRAGON_ARCH).unwrap();
    let dead = s.find_in_hand(P0, &LLANOWAR_DEAD).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, arch, "multicolored");
    let s = resolve_top(&activate(&s, P0, arch, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice { .. }) = s.pending else {
        panic!("expected a choice, got {:?}", s.pending)
    };
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &LLANOWAR_DEAD).is_none());
    let taken = choose(&s, P0, vec![dead]);
    assert!(taken.find_on_battlefield(P0, &LLANOWAR_DEAD).is_some());
    assert_eq!(taken.player(P0).hand.len(), 2);
}

// ----- Mask of Intolerance -----

/// 3 damage at the upkeep of a player with four basic land types, not three
/// types, and only that player.
#[test]
fn mask_of_intolerance_punishes_four_land_types() {
    let life = |active_lands: &[OracleId], other_lands: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[MASK_OF_INTOLERANCE])
            .battlefield(P0, other_lands)
            .battlefield(P1, active_lands)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Draw);
        (s.player(P0).life, s.player(P1).life)
    };
    let four = [PLAINS, ISLAND, SWAMP, MOUNTAIN];
    assert_eq!(life(&four, &[]), (20, 17));
    assert_eq!(life(&[PLAINS, ISLAND, SWAMP, SWAMP], &[]), (20, 20));
    // The other player's lands don't count for this player.
    assert_eq!(life(&[PLAINS], &four), (20, 20));
}

/// A reduction may cut the mana for the kicker's X instead of the {2}, so
/// other mana may pay that much more (601.2f, 118.7a).
#[test]
fn emblazoned_golem_reduced_takes_colorless_mana_beside_its_x() {
    use ManaType::*;
    let run = |mana: &[(ManaType, u32)], x: u32| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[FOUNDRY_INSPECTOR])
            .hand(P0, &[EMBLAZONED_GOLEM]);
        for (kind, n) in mana {
            sc = sc.mana(P0, *kind, *n);
        }
        let s = sc.build();
        let card = s.find_in_hand(P0, &EMBLAZONED_GOLEM).unwrap();
        let cast = GameAction::cast(P0, card).x(x).payment(kicked(&[]));
        let s = resolve_top(&apply(&s, cast.build(), &ApplyFlags::NONE).ok()?);
        s.power(bf(&s, P0, &EMBLAZONED_GOLEM))
    };
    // {1} and X = 2, or {2} and one mana on X.
    assert_eq!(run(&[(White, 1), (Green, 1), (Colorless, 1)], 2), Some(3));
    assert_eq!(run(&[(Green, 1), (Colorless, 2)], 2), Some(3));
    assert_eq!(run(&[(Green, 3)], 2), Some(3));
    assert_eq!(run(&[(Colorless, 3)], 2), None);
    assert_eq!(run(&[(Green, 1), (Colorless, 3)], 3), None);
}
