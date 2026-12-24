//! Behaviour tests for the cards of the HarperPrism book promos: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

#[test]
fn sewers_of_estark_makes_an_attacker_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SEWERS_OF_ESTARK])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = plenty(Scenario::new(), P0).add_to(&attack(&s, P0, &[bears], P1));
    let s = play(&s, P0, &SEWERS_OF_ESTARK, obj(bears));
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    assert!(s.pending.is_none() || try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
}

/// The blocker and what it blocks deal no combat damage; everything else
/// does. A creature out of combat is a legal target, with no effect.
#[test]
fn sewers_of_estark_stops_the_damage_of_a_block() {
    let scenario = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SHIVAN_DRAGON, SERRA_ANGEL])
            .battlefield(P1, &[WALL_OF_AIR, WALKING_CORPSE])
            .hand(P0, &[SEWERS_OF_ESTARK])
            .build()
    };
    let s = scenario();
    let (dragon, angel) = (bf(&s, P0, &SHIVAN_DRAGON), bf(&s, P0, &SERRA_ANGEL));
    let (wall, corpse) = (bf(&s, P1, &WALL_OF_AIR), bf(&s, P1, &WALKING_CORPSE));
    let blocked = || {
        let s = to_declare_blockers(&attack(&scenario(), P0, &[dragon, angel], P1));
        let s = block(&s, P1, wall, angel);
        plenty(Scenario::new(), P0).add_to(&s)
    };
    let after = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
    let damage = |s: &GameState, id| s.object(id).unwrap().damage;

    let s = after(&play(&blocked(), P0, &SEWERS_OF_ESTARK, obj(wall)));
    assert_eq!((damage(&s, wall), damage(&s, angel)), (0, 0));
    assert_eq!(s.player(P1).life, 15, "the Dragon wasn't blocked");

    let s = after(&play(&blocked(), P0, &SEWERS_OF_ESTARK, obj(corpse)));
    assert_eq!((damage(&s, wall), damage(&s, angel)), (4, 1));
}
