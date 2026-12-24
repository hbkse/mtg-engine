//! Behaviour tests for the black Urza's Destiny (UDS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Bubbling Muck: "Until end of turn, whenever a player taps a Swamp for mana, that
/// player adds an additional {B}." Rulings: any land with the type, also
/// one that enters after it resolved.
#[test]
fn bubbling_muck_adds_mana_for_either_player() {
    let s = Scenario::new()
        .hand(P0, &[BUBBLING_MUCK, SWAMP])
        .battlefield(P1, &[BLOOD_CRYPT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BUBBLING_MUCK, vec![], Payment::from_pool()));
    let s = play_land(&s, P0, &SWAMP);
    let tap = |s: &GameState, p, card: &OracleId, kind| {
        let id = s.find_on_battlefield(p, card).unwrap();
        activate_for_mana(s, p, id, 0, Payment::default(), kind).unwrap()
    };
    let mine = tap(&s, P0, &SWAMP, ManaType::Black);
    assert_eq!(mine.player(P0).mana_pool.get(ManaType::Black), 2);
    let s = act(&s, GameAction::pass(P0));
    let theirs = tap(&s, P1, &BLOOD_CRYPT, ManaType::Red);
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Red), 1);
    assert_eq!(theirs.player(P1).mana_pool.get(ManaType::Black), 1);
    let forest = tap(&s, P1, &FOREST, ManaType::Green);
    assert_eq!(forest.player(P1).mana_pool.total(), 1);
}

/// Phyrexian Negator's controller sacrifices as many as the damage, even
/// once it's gone itself.
#[test]
fn phyrexian_negator_costs_permanents() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PHYREXIAN_NEGATOR, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let it = s.find_on_battlefield(P0, &PHYREXIAN_NEGATOR).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, s.permanents_controlled_by(P0)[..3].to_vec());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

/// It can target itself, but it's exiled before the card returns.
#[test]
fn body_snatcher_returns_another() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BODY_SNATCHER])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let it = s.find_on_battlefield(P0, &BODY_SNATCHER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    let at = |c: &OracleId| {
        let card = s.find_in_graveyard(P0, c).unwrap();
        resolve_stack(&choose_targets(&s, P0, vec![Target::Object(card)]))
    };
    let angel = at(&SERRA_ANGEL);
    assert!(angel.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    exiled(&angel, &BODY_SNATCHER);
    let itself = at(&BODY_SNATCHER);
    exiled(&itself, &BODY_SNATCHER);
    assert!(itself.battlefield.is_empty());
}
