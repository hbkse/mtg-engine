//! Stronghold (STH): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Invasion Plans: everything blocks if able, as the attacking player says,
/// on either player's turn.
#[test]
fn invasion_plans_lets_the_attacker_choose_the_blocks() {
    for controller in [P0, P1] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(controller, &[INVASION_PLANS])
            .battlefield(P0, &[HILL_GIANT, LLANOWAR_ELVES])
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
        let (giant, elves) = (find(P0, &HILL_GIANT), find(P0, &LLANOWAR_ELVES));
        let angel = find(P1, &SERRA_ANGEL);
        let s = to_declare_blockers(&attack(&s, P0, &[giant, elves], P1));
        assert!(try_declare_blocks(&s, P1, &[(angel, giant)]).is_err());
        assert!(try_declare_blocks(&s, P0, &[]).is_err(), "it must block");
        let s = try_declare_blocks(&s, P0, &[(angel, elves)]).unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.player(P1).life, 17);
    }
}

/// Mogg Bombers: another creature entering sets it off once more for each,
/// and the damage comes even if it's gone.
#[test]
fn mogg_bombers_explodes_for_another_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOGG_BOMBERS])
        .hand(P0, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &MOGG_BOMBERS).is_some());
}

/// Mogg Infestation: two Goblins for each creature that died, none for one
/// that regenerated.
#[test]
fn mogg_infestation_counts_the_creatures_that_died() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[MOGG_INFESTATION])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, DARKLING_STALKER])
        .build();
    let on = vec![Target::Player(P1)];
    let s = cast(&s, P0, &MOGG_INFESTATION, on, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let stalker = s.find_on_battlefield(P1, &DARKLING_STALKER).unwrap();
    let i = ability_index(&s, stalker, "Regenerate");
    let s = activate(&s, P1, stalker, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.object(stalker).is_some());
    assert_eq!(s.battlefield.len(), 5);
    let token = *s.battlefield.last().unwrap();
    assert_eq!(s.object(token).unwrap().controller, P1);
}

/// Heat of Battle: 1 damage for each creature that blocks.
#[test]
fn heat_of_battle_burns_blockers_controllers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEAT_OF_BATTLE, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let blockers = [SERRA_ANGEL, GRIZZLY_BEARS].map(|c| s.find_on_battlefield(P1, &c).unwrap());
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = try_declare_blocks(&s, P1, &blockers.map(|b| (b, giant))).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}
