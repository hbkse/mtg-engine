//! Behaviour tests for the cards of Game Night: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == player)
        .filter(|id| face_name(s, **id) == name)
        .count()
}

/// Rule 508.6: an opponent whose planeswalker you attacked isn't one you
/// attacked.
#[test]
fn militant_angel_counts_opponents_you_attacked() {
    let cast_after = |target: Option<fn(&GameState) -> AttackTarget>| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SERRA_ANGEL])
            .permanent(P1, test_jace())
            .hand(P0, &[MILITANT_ANGEL])
            .build();
        let attackers = target.map_or(vec![], |t| {
            vec![AttackDeclaration {
                attacker: bf(&s, P0, &SERRA_ANGEL),
                target: t(&s),
            }]
        });
        let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let s = plenty(Scenario::new(), P0).add_to(&s);
        resolve_stack(&play(&s, P0, &MILITANT_ANGEL, vec![]))
    };
    assert_eq!(named(&cast_after(None), P0, "Knight Token"), 0);
    let jace = cast_after(Some(|s| {
        AttackTarget::Planeswalker(bf(s, P1, &OracleId::new("test-jace")))
    }));
    assert_eq!(named(&jace, P0, "Knight Token"), 0);
    let s = cast_after(Some(|_| AttackTarget::Player(P1)));
    assert_eq!(named(&s, P0, "Knight Token"), 1);
}

#[test]
fn inspired_sphinx_draws_and_makes_thopters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INSPIRED_SPHINX])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &INSPIRED_SPHINX, vec![]));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&use_ability(&s, P0, &INSPIRED_SPHINX, "Thopter", vec![]).unwrap());
    assert_eq!(named(&s, P0, "Thopter Token"), 1);
}
