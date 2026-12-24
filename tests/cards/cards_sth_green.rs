//! Stronghold (STH): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Constant Mists: a land sacrificed buys it back; no combat damage.
#[test]
fn constant_mists_is_bought_back_with_a_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CONSTANT_MISTS])
        .battlefield(P0, &[FOREST, HILL_GIANT])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Buyback, AdditionalCost::Sacrifice(forest)];
    let s = resolve_top(&cast(&s, P0, &CONSTANT_MISTS, vec![], payment));
    assert!(s.find_in_hand(P0, &CONSTANT_MISTS).is_some());
    assert!(s.object(forest).is_none());
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

/// Lowland Basilisk: what it damages is destroyed at end of combat.
#[test]
fn lowland_basilisk_kills_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOWLAND_BASILISK])
        .battlefield(P1, &[WALL_OF_STONE])
        .build();
    let (basilisk, wall) = (s.battlefield[0], s.battlefield[1]);
    let s = to_declare_blockers(&attack(&s, P0, &[basilisk], P1));
    let s = block(&s, P1, wall, basilisk);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.stack.is_empty()
    });
    assert!(s.object(wall).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(wall).is_none());
}

/// Endangered Armodon is sacrificed for a creature with toughness 2 or less
/// of yours, not of theirs.
#[test]
fn endangered_armodon_hates_small_company() {
    for (controller, stays) in [(P0, false), (P1, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[ENDANGERED_ARMODON])
            .battlefield(controller, &[GRIZZLY_BEARS])
            .build();
        let it = s.battlefield[0];
        let s = resolve_top(&act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1)));
        assert_eq!(s.object(it).is_some(), stays);
    }
}

/// Elven Rite: two counters on one creature or one on each of two.
#[test]
fn elven_rite_distributes_two_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELVEN_RITE])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (giant, bears) = (s.battlefield[0], s.battlefield[1]);
    let powers = |on: [ObjectId; 2]| {
        let on = on.map(Target::Object).to_vec();
        let s = resolve_top(&cast(&s, P0, &ELVEN_RITE, on, Payment::from_pool()));
        (s.power(giant).unwrap(), s.power(bears).unwrap())
    };
    assert_eq!(powers([giant, giant]), (5, 2));
    assert_eq!(powers([giant, bears]), (4, 3));
}

/// Provoke: only a creature you don't control; it untaps and must block.
#[test]
fn provoke_untaps_and_forces_a_block() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PROVOKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .build();
    let (bears, giant) = (s.battlefield[0], s.battlefield[1]);
    let on = |id| vec![Target::Object(id)];
    assert!(try_cast(&s, P0, &PROVOKE, on(bears), Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &PROVOKE, on(giant), Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
}
