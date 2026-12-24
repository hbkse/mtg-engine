//! Behaviour tests for the green cards of Commander 2016 (C16): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// {1} less for each creature the opponent controls, never your own; the
/// counters go on your other creatures.
#[test]
fn primeval_protector_costs_less_against_an_army() {
    let with = |generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[PRIMEVAL_PROTECTOR])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, SOL_RING])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(&s, P0, &PRIMEVAL_PROTECTOR, vec![], Payment::from_pool())
    };
    assert!(with(7).is_err());
    let s = resolve_stack(&with(8).unwrap());
    assert_eq!(counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(counters(&s, bf(&s, P0, &PRIMEVAL_PROTECTOR)), 0);
    assert_eq!(counters(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

#[test]
fn stonehoof_chieftain_leads_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEHOOF_CHIEFTAIN, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let chief = bf(&s, P0, &STONEHOOF_CHIEFTAIN);
    let s = attack(&s, P0, &[chief, bears], P1);
    assert_eq!(s.stack.len(), 1, "not for itself");
    let s = resolve_top(&s);
    let gained =
        |id| s.has_keyword(id, Keyword::Trample) && s.has_keyword(id, Keyword::Indestructible);
    assert!(gained(bears));
    assert!(!gained(bf(&s, P0, &HILL_GIANT)));
}

/// One target on each side, both chosen as it triggers.
#[test]
fn evolutionary_escalation_grows_both_sides() {
    let upkeep = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[EVOLUTIONARY_ESCALATION, GRIZZLY_BEARS])
            .battlefield(P1, theirs);
        at_upkeep_of(s, P0)
    };
    let s = upkeep(&[HILL_GIANT, SERRA_ANGEL]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let targets = vec![Target::Object(bears), Target::Object(giant)];
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!((counters(&s, bears), counters(&s, giant)), (3, 3));
    let s = upkeep(&[]);
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no second target"
    );
}

/// A card at once, and one for each blocker the opponent declares later that
/// turn.
#[test]
fn benefactors_draught_draws_for_blockers() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BENEFACTORS_DRAUGHT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &BENEFACTORS_DRAUGHT, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.permanents().all(|o| !o.tapped));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (giant, cub) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &BEAR_CUB));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(giant, bears), (cub, bears)]).unwrap();
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 3);
}

/// Up to two cards, {5}{G} against one opponent, and the spell is exiled.
#[test]
fn seeds_of_renewal_returns_two_cards() {
    let with = |generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[SEEDS_OF_RENEWAL])
            .graveyard(P0, &[SHOCK, FOREST, HILL_GIANT])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        let targets = [SHOCK, FOREST]
            .iter()
            .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
            .collect();
        try_cast(&s, P0, &SEEDS_OF_RENEWAL, targets, Payment::from_pool())
    };
    assert!(with(4).is_err());
    let s = resolve_top(&with(5).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    exiled(&s, &SEEDS_OF_RENEWAL);
}

/// With no target it still resolves and is exiled.
#[test]
fn seeds_of_renewal_without_targets() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SEEDS_OF_RENEWAL])
        .build();
    let s = play(&s, P0, &SEEDS_OF_RENEWAL, vec![]);
    exiled(&s, &SEEDS_OF_RENEWAL);
}
