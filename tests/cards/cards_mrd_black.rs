//! Behaviour tests for the black Mirrodin (MRD) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

#[test]
fn betrayal_of_flesh_entwined_sacrifices_three_lands_and_does_both() {
    let s = Scenario::new()
        .hand(P0, &[BETRAYAL_OF_FLESH])
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.player(P0).graveyard[0];
    let card = s.find_in_hand(P0, &BETRAYAL_OF_FLESH).unwrap();
    let cast = |lands: usize| {
        let action = GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .targets(vec![Target::Object(bears), Target::Object(giant)])
            .payment(Payment {
                additional: s.permanents_controlled_by(P0)[..lands]
                    .iter()
                    .map(|l| AdditionalCost::Sacrifice(*l))
                    .collect(),
                ..Payment::from_pool()
            })
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(cast(2).is_err());
    let s = resolve_top(&cast(3).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Flayed Nim: the damaged creature's controller loses the life.
#[test]
fn flayed_nim_drains_through_the_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FLAYED_NIM])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let nim = on(&s, P0, &FLAYED_NIM);
    let s = to_declare_blockers(&attack(&s, P0, &[nim], P1));
    let s = block(&s, P1, on(&s, P1, &HILL_GIANT), nim);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Spoils of the Vault: 1 life for each exiled card, not the one kept; the
/// whole library when the card isn't there.
#[test]
fn spoils_of_the_vault_costs_what_it_exiles() {
    for (called, life, hand) in [("Hill Giant", 18, 1), ("Murder", 16, 0)] {
        let s = Scenario::new()
            .hand(P0, &[SPOILS_OF_THE_VAULT])
            .library(P0, &[FOREST, SWAMP, HILL_GIANT, FOREST])
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = resolve_top(&go(&s, P0, &SPOILS_OF_THE_VAULT, vec![]));
        let s = name(&s, P0, called);
        assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (life, hand));
    }
}

/// Moriok Scavenger: an artifact creature card alone.
#[test]
fn moriok_scavenger_returns_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MORIOK_SCAVENGER])
        .graveyard(P0, &[ORNITHOPTER, HILL_GIANT, CHROME_MOX])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&go(&s, P0, &MORIOK_SCAVENGER, vec![]));
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(thopter)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}
