//! Behaviour tests for the white cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Ori, Plate Stacker: only the opponents' artifacts and enchantments; 1
/// life for each actually destroyed, not for an indestructible one
/// (ruling).
#[test]
fn ori_destroys_theirs_and_gains_life_for_each_destroyed() {
    let s = Scenario::new()
        .hand(P0, &[ORI_PLATE_STACKER])
        .battlefield(P0, &[SOL_RING])
        .battlefield(
            P1,
            &[SOL_RING, GLORIOUS_ANTHEM, DARKSTEEL_INGOT, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::White, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ORI_PLATE_STACKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_INGOT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// "Bilbo can't be blocked by creatures with power 3 or greater."
#[test]
fn bilbo_unexpected_adventurer_cant_be_blocked_by_the_strong() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_UNEXPECTED_ADVENTURER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let bilbo = bf(&s, P0, &BILBO_UNEXPECTED_ADVENTURER);
    let s = attack(&at_declare_attackers(&s), P0, &[bilbo], P1);
    let s = to_declare_blockers(&s);
    let blocks = |b: ObjectId| try_declare_blocks(&s, P1, &[(b, bilbo)]);
    assert!(blocks(bf(&s, P1, &HILL_GIANT)).is_err());
    assert!(blocks(bf(&s, P1, &GRIZZLY_BEARS)).is_ok());
}

/// Bilbo hits; the state with his trigger's targets asked.
fn bilbo_hits(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_UNEXPECTED_ADVENTURER])
        .graveyard(P0, mine)
        .graveyard(P1, theirs)
        .build();
    let bilbo = bf(&s, P0, &BILBO_UNEXPECTED_ADVENTURER);
    let s = attack(&at_declare_attackers(&s), P0, &[bilbo], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage
            && (s.priority.is_some() || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    })
}

/// "Put up to one target nonland permanent card with mana value 3 or less
/// from a graveyard onto the battlefield under its owner's control."
#[test]
fn bilbo_unexpected_adventurer_returns_a_card_to_its_owner() {
    let s = bilbo_hits(&[GRIZZLY_BEARS, SHOCK, FOREST, SERRA_ANGEL], &[SOL_RING]);
    let try_target = |p: PlayerId, card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(s.find_in_graveyard(p, card).unwrap())],
            },
            &ApplyFlags::NONE,
        )
    };
    for card in [&SHOCK, &FOREST, &SERRA_ANGEL] {
        assert!(try_target(P0, card).is_err(), "{card}");
    }
    let mine = resolve_top(&try_target(P0, &GRIZZLY_BEARS).unwrap());
    assert!(mine.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let theirs = resolve_top(&try_target(P1, &SOL_RING).unwrap());
    assert!(theirs.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(theirs.find_on_battlefield(P0, &SOL_RING).is_none());
    // Up to one: none is fine.
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert!(none.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}
