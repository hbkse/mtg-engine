//! Behaviour tests for the green Darksteel (DST) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

/// Tel-Jilad Wolf grows for each artifact creature blocking it only.
#[test]
fn tel_jilad_wolf_grows_against_artifact_creatures() {
    for (blocker, power) in [(ORNITHOPTER, 5), (GRIZZLY_BEARS, 2)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TEL_JILAD_WOLF])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let wolf = on(&s, P0, &TEL_JILAD_WOLF);
        let s = to_declare_blockers(&attack(&s, P0, &[wolf], P1));
        let s = resolve_stack(&block(&s, P1, on(&s, P1, &blocker), wolf));
        assert_eq!(s.power(wolf), Some(power));
    }
}

/// Reap and Sow entwined: a land dies and another is found.
#[test]
fn reap_and_sow_does_both() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[REAP_AND_SOW])
        .library(P0, &[SWAMP, HILL_GIANT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let card = s.find_in_hand(P0, &REAP_AND_SOW).unwrap();
    let forest = Target::Object(on(&s, P1, &FOREST));
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .targets(vec![forest])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(!has(&s, P1, &FOREST) && has(&s, P0, &SWAMP));
}

/// Tanglewalker: only a player with an artifact land can't block.
#[test]
fn tanglewalker_slips_past_artifact_lands() {
    for (land, blocks) in [(TREE_OF_TALES, false), (FOREST, true), (SOL_RING, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TANGLEWALKER])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let it = on(&s, P0, &TANGLEWALKER);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[it], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || s.turn.step == Step::PostcombatMain
        });
        let can = s.pending.is_some() && try_declare_blocks(&s, P1, &[(bears, it)]).is_ok();
        assert_eq!(can, blocks);
    }
}
