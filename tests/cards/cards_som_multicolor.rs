//! Behaviour tests for the multicolor Scars of Mirrodin (SOM) cards: each
//! test activates or triggers the card and checks the result against its
//! oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Venser, the Sojourner: "+2: Exile target permanent you own. Return it to
/// the battlefield under your control at the beginning of the next end step."
/// Ruling: it returns even if Venser is gone; the target is a permanent you
/// own, not the opponent's.
#[test]
fn venser_plus_two_blinks_a_permanent_you_own() {
    let s = Scenario::new()
        .battlefield(P0, &[VENSER_THE_SOJOURNER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let venser = s.find_on_battlefield(P0, &VENSER_THE_SOJOURNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, venser, "Exile target permanent you own");
    assert!(
        activate(
            &s,
            P0,
            venser,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            venser,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(), "back");
}

/// Venser, the Sojourner: "-1: Creatures can't be blocked this turn." Ruling:
/// all creatures, including ones that arrive later and ones you don't control.
#[test]
fn venser_minus_one_makes_every_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[VENSER_THE_SOJOURNER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let venser = s.find_on_battlefield(P0, &VENSER_THE_SOJOURNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, venser, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, venser, i, vec![], Payment::default()).unwrap());
    assert!(s.cant_be_blocked(bears));
    assert!(s.cant_be_blocked(giant));
}

/// Venser, the Sojourner: "-8: You get an emblem with 'Whenever you cast a
/// spell, exile target permanent.'"
#[test]
fn venser_emblem_exiles_a_permanent_whenever_you_cast_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[VENSER_THE_SOJOURNER])
        .counters(P0, &VENSER_THE_SOJOURNER, CounterKind::Loyalty, 5)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let venser = s.find_on_battlefield(P0, &VENSER_THE_SOJOURNER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, venser, "emblem");
    let s = resolve_top(&activate(&s, P0, venser, i, vec![], Payment::default()).unwrap());
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    assert_eq!(c.stack.len(), 2, "the trigger is above the spell");
    let c = settle(&c);
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(c.player(P1).life, 17);
}
