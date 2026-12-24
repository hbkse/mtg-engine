//! Behaviour tests for the green Commander 2011 (CMD) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Hydra Omnivore: with one opponent there's no "other opponent": nobody
/// else is dealt damage, and the damaged player isn't dealt it twice.
#[test]
fn hydra_omnivore_has_no_other_opponent() {
    let s = Scenario::new().battlefield(P0, &[HYDRA_OMNIVORE]).build();
    let s = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &HYDRA_OMNIVORE)));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 12));
}

/// Vow of Wildness: +3/+3, trample, and no attack on the Aura's controller.
#[test]
fn vow_of_wildness_gives_trample() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &VOW_OF_WILDNESS, P1, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
}

/// Tribute to the Wild: the opponent sacrifices an artifact or enchantment
/// of their choice.
#[test]
fn tribute_to_the_wild_takes_an_artifact_or_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRIBUTE_TO_THE_WILD])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &TRIBUTE_TO_THE_WILD, vec![]);
    let s = choose(&s, P1, vec![bf(&s, P1, &GLORIOUS_ANTHEM)]);
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Collective Voyage: each player finds up to the total, tapped, under their
/// own control; paying nothing still searches and shuffles.
#[test]
fn collective_voyage_fetches_basics_for_each_player() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[COLLECTIVE_VOYAGE])
        .library(P0, &[FOREST, FOREST, FOREST, GRIZZLY_BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND, TAIGA])
        .build();
    let s = play(&s, P0, &COLLECTIVE_VOYAGE, vec![]);
    let s = pay(&s, P0, Some(Payment::from_pool().times(1)));
    let s = pay(&s, P1, Some(Payment::from_pool().times(1)));
    let basics = |s: &GameState, p: PlayerId, card: &OracleId| -> Vec<ObjectId> {
        s.player(p)
            .library
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
            .collect()
    };
    let forests = basics(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: forests.clone(),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P0, forests[..2].to_vec());
    let islands = basics(&s, P1, &ISLAND);
    let s = choose(&s, P1, islands[..1].to_vec());
    let lands = |p: PlayerId| s.permanents_controlled_by(p);
    assert_eq!((lands(P0).len(), lands(P1).len()), (2, 1));
    assert!(
        lands(P0)
            .into_iter()
            .chain(lands(P1))
            .all(|id| s.object(id).unwrap().tapped)
    );
}

/// Collective Voyage with nothing paid: nobody finds anything.
#[test]
fn collective_voyage_with_nothing_paid() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COLLECTIVE_VOYAGE])
        .library(P0, &[FOREST])
        .library(P1, &[ISLAND])
        .build();
    let s = play(&s, P0, &COLLECTIVE_VOYAGE, vec![]);
    let s = pay(&pay(&s, P0, None), P1, None);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.permanents_controlled_by(P0).is_empty());
}
