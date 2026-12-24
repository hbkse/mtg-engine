//! Behaviour tests for the blue cards of Phyrexia: All Will Be One Commander
//! (ONC), each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn mirage_mockery_copies_one_or_both() {
    let s = Scenario::new()
        .hand(P0, &[MIRAGE_MOCKERY])
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[MEMNITE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let card = s.find_in_hand(P0, &MIRAGE_MOCKERY).unwrap();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mock = |modes: &[usize], targets: &[ObjectId]| {
        let action = GameAction::cast(P0, card);
        let action = match modes {
            [one] => action.mode(*one),
            _ => action.modes(modes.to_vec()),
        };
        let action = action
            .targets(targets.iter().map(|id| Target::Object(*id)).collect())
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(mock(&[0], &[bears]).is_err(), "not an artifact");
    assert!(mock(&[1], &[thopter]).is_err(), "an artifact");
    assert!(mock(&[0], &[bf(&s, P1, &MEMNITE)]).is_err(), "not yours");
    let one = mock(&[1], &[bears]).unwrap();
    assert_eq!(one.player(P0).mana_pool.units.len(), 3);
    let one = resolve_top(&one);
    assert_eq!(one.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    let both = mock(&[0, 1], &[thopter, bears]).unwrap();
    assert!(both.player(P0).mana_pool.units.is_empty(), "entwined");
    let both = resolve_top(&both);
    assert_eq!(both.find_all_on_battlefield(P0, &ORNITHOPTER).len(), 2);
    assert_eq!(both.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
}

/// Synthesis Pod activated, its {U/P} paid with 2 life, by exiling a spell
/// cast from the hand for `mana`, and resolved.
fn pod(spell: OracleId, x: u32, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&spell))
        .battlefield(P0, &[SYNTHESIS_POD])
        .library(P1, library)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast_x(
        &s,
        P0,
        &spell,
        vec![Target::Player(P1)],
        x,
        Payment::from_pool(),
    );
    let on_stack = s.stack.last().unwrap().source_object();
    let pod = bf(&s, P0, &SYNTHESIS_POD);
    let i = ability_index(&s, pod, "Exile a spell");
    let paid = Payment {
        additional: vec![AdditionalCost::Exile(on_stack)],
        phyrexian_life: 1,
        ..Payment::from_pool()
    };
    let target = vec![Target::Player(P1)];
    assert!(activate(&s, P0, pod, i, target.clone(), Payment::from_pool()).is_err());
    let s = activate(&s, P0, pod, i, target, paid).unwrap();
    assert_eq!(s.stack.len(), 1, "the spell is gone");
    assert_eq!(s.player(P0).life, 18);
    resolve_top(&s)
}

#[test]
fn synthesis_pod_turns_a_spell_into_one_costing_one_more() {
    let library = [SOL_RING, FOREST, GRIZZLY_BEARS, HILL_GIANT];
    // Lightning Bolt's mana value is 1: the Bears.
    let s = pod(LIGHTNING_BOLT, 0, &library);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P1).library.len(), 3);
    let taken = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(taken.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn synthesis_pod_counts_x_on_the_stack() {
    // Blaze with X = 2 is {2}{R}: mana value 3, so a card with 4.
    let s = pod(BLAZE, 2, &[GRIZZLY_BEARS, SOL_RING, HILL_GIANT, FOREST]);
    exiled(&s, &HILL_GIANT);
    // None there: all is revealed and shuffled, nothing is exiled.
    let s = pod(BLAZE, 2, &[GRIZZLY_BEARS, SOL_RING]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2);
}
