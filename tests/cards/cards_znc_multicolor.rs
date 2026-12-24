//! Behaviour tests for the multicolor Zendikar Rising Commander (ZNC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obuun(scenario: Scenario) -> GameState {
    let s = plenty(
        scenario.battlefield(P0, &[OBUUN_MUL_DAYA_ANCESTOR, FOREST]),
        P0,
    )
    .battlefield(P1, &[ISLAND])
    .build();
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Obuun: a land you control becomes a 3/3 Elemental creature with trample
/// and haste, still a land, until end of turn.
#[test]
fn obuun_animates_a_land() {
    let s = obuun(
        Scenario::new()
            .counters(P0, &OBUUN_MUL_DAYA_ANCESTOR, CounterKind::PlusOnePlusOne, 1)
            .unknown_library(P1, 3),
    );
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let forest = bf(&s, P0, &FOREST);
    let island = bf(&s, P1, &ISLAND);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(island)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert_eq!(pt(&s, forest), (4, 4), "Obuun's power");
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Elemental") && c.has_subtype("Forest"));
    assert!(c.has_type(CardType::Land) && c.has_type(CardType::Creature));
    assert!(s.has_keyword(forest, Keyword::Trample));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.is_creature(forest));
}

/// "Up to one target": it may be declined. If Obuun has left, its last power
/// is used (608.2h).
#[test]
fn obuun_target_is_optional_and_its_last_power_counts() {
    let s = obuun(Scenario::new());
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(!s.is_creature(bf(&s, P0, &FOREST)));

    let s = obuun(
        Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[LIGHTNING_BOLT]),
    );
    let forest = bf(&s, P0, &FOREST);
    let who = bf(&s, P0, &OBUUN_MUL_DAYA_ANCESTOR);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(who)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &OBUUN_MUL_DAYA_ANCESTOR).is_some());
    assert_eq!(pt(&s, forest), (3, 3));
}

/// Landfall: a +1/+1 counter on any target creature.
#[test]
fn obuun_landfall_puts_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[OBUUN_MUL_DAYA_ANCESTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
}
