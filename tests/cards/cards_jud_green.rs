//! Behaviour tests for the green Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Battlefield Scrounger: three cards on the bottom, once a turn, and the
/// ability resolves with threshold gone.
#[test]
fn battlefield_scrounger_buries_three_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_SCROUNGER])
        .graveyard(P0, &[FOREST; 7])
        .library(P0, &[SHOCK])
        .build();
    let it = s.find_on_battlefield(P0, &BATTLEFIELD_SCROUNGER).unwrap();
    let go = |s: &GameState, n: usize| {
        let paid = Payment {
            additional: s.player(P0).graveyard[..n]
                .iter()
                .map(|c| AdditionalCost::PutIntoGraveyard(*c))
                .collect(),
            ..Payment::default()
        };
        activate(s, P0, it, 0, vec![], paid)
    };
    let s = go(&s, 3).unwrap();
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let s = resolve_top(&s);
    assert_eq!(s.power(it), Some(6));
    assert!(go(&s, 3).is_err());
}

/// Genesis: from the graveyard, {2}{G} for a creature card, itself too.
#[test]
fn genesis_returns_creatures_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .graveyard(P0, &[GENESIS, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lands = s.objects_matching(&ObjectFilter::permanent(), P0, None);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Nullmage Advocate: two cards for an artifact or enchantment.
#[test]
fn nullmage_advocate_destroys_for_two_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NULLMAGE_ADVOCATE])
        .battlefield(P1, &[MOX_RUBY])
        .graveyard(P1, &[SHOCK, OPT])
        .build();
    let it = s.find_on_battlefield(P0, &NULLMAGE_ADVOCATE).unwrap();
    let mut targets: Vec<_> = s.player(P1).graveyard.iter().map(|c| obj(*c)).collect();
    targets.push(obj(s.find_on_battlefield(P1, &MOX_RUBY).unwrap()));
    let s = activate(&s, P0, it, 0, targets, Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &MOX_RUBY).is_some());
}

/// Seedtime: your turn only; an extra turn for a blue spell of theirs.
#[test]
fn seedtime_punishes_a_blue_spell() {
    let s = Scenario::new()
        .hand(P0, &[SEEDTIME])
        .hand(P1, &[OPT])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let turn = s.turn.number;
    let next = |s: &GameState| {
        let s = resolve_stack(&cast(s, P0, &SEEDTIME, vec![], Payment::from_pool()));
        advance_until(&s, |s| s.turn.number > turn)
            .turn
            .active_player
    };
    assert_eq!(next(&s), P1);
    let s = act(&s, GameAction::pass(P0));
    let s = keep_all(&resolve_top(&cast(
        &s,
        P1,
        &OPT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(next(&s), P0);
}

/// Serene Sunset: only the targets' combat damage.
#[test]
fn serene_sunset_calms_x_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, AIR_ELEMENTAL])
        .hand(P0, &[SERENE_SUNSET])
        .mana(P0, ManaType::Green, 3)
        .build();
    let at = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (giant, bears, air) = (at(&HILL_GIANT), at(&GRIZZLY_BEARS), at(&AIR_ELEMENTAL));
    let targets = vec![obj(giant), obj(air)];
    let s = cast_x(&s, P0, &SERENE_SUNSET, targets, 2, Payment::from_pool());
    let s = resolve_top(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears, air], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
}
