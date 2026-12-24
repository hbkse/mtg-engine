//! Behaviour tests for the multicolor Teenage Mutant Ninja Turtles Eternal
//! (TMC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Heroes in a Half Shell: one trigger for the damage dealt together: a
/// counter on each Mutant, Ninja or Turtle that connected, and one card.
#[test]
fn heroes_in_a_half_shell_grow_together() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HEROES_IN_A_HALF_SHELL,
                DEFINITELY_NOT_A_TURTLE,
                GRIZZLY_BEARS,
                DONATELLO_RAD_SCIENTIST,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let [heroes, turtle, bears, donatello] = [
        HEROES_IN_A_HALF_SHELL,
        DEFINITELY_NOT_A_TURTLE,
        GRIZZLY_BEARS,
        DONATELLO_RAD_SCIENTIST,
    ]
    .map(|c| bf(&s, P0, &c));
    let s = attack(&s, P0, &[heroes, turtle, bears, donatello], P1);
    let s = block(
        &to_declare_blockers(&s),
        P1,
        bf(&s, P1, &HILL_GIANT),
        donatello,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 10);
    assert_eq!(
        [heroes, turtle, bears, donatello].map(|id| counters(&s, id)),
        [1, 1, 0, 0]
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn split_position() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[DOUBLE_JUMP_FLYING_KICK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &DOUBLE_JUMP_FLYING_KICK).unwrap();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    (s, card, bears, angel)
}

/// Double Jump: base 5/5 until end of turn, under the counters; the flying
/// counter stays.
#[test]
fn double_jump_leaves_a_flying_counter() {
    let (s, card, bears, angel) = split_position();
    let jump = |t| try_cast_half(&s, P0, card, SplitHalf::Left, vec![Target::Object(t)], 0);
    assert!(jump(angel).is_err(), "a creature you control");
    let s = resolve_top(&jump(bears).unwrap());
    assert_eq!(pt(&s, bears), (6, 6));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Double Jump // Flying Kick, fused: the jump first, so the kick deals the
/// new power.
#[test]
fn double_jump_flying_kick_fused() {
    let (s, card, bears, angel) = split_position();
    let kick = try_cast_half(
        &s,
        P0,
        card,
        SplitHalf::Right,
        vec![Target::Object(bears), Target::Object(angel)],
        0,
    );
    let s1 = resolve_top(&kick.unwrap());
    assert_eq!(s1.object(angel).unwrap().damage, 3);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(bears),
                Target::Object(bears),
                Target::Object(angel),
            ])
            .payment(Payment::from_pool())
            .fused()
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}
