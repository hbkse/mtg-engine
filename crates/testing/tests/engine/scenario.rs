//! `Scenario`, the builder for test and prepared positions.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// The example in the facade's documentation (`crates/core/src/lib.rs`).
#[test]
fn scenario_starts_in_the_precombat_main_phase() {
    let p0 = PlayerId(0);
    let s = Scenario::new()
        .battlefield(p0, &[FOREST, FOREST])
        .hand(p0, &[BEAR_CUB])
        .build();
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert_eq!(s.priority, Some(p0));
}

#[test]
fn scenario_can_put_cards_in_exile() {
    let s = Scenario::new().exile(P1, &[BEAR_CUB]).build();
    assert_eq!(s.exile.len(), 1);
    let bear = s.exile[0];
    assert_eq!(s.object(bear).unwrap().owner, P1);
    assert_eq!(s.object(bear).unwrap().zone, Zone::Exile);
}

/// `Scenario::add_to` adds cards and mana to an existing position without
/// touching its turn, step, life, priority or existing objects.
#[test]
fn scenario_add_to_appends_to_an_existing_state() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .turn(4)
        .life(P1, 7)
        .battlefield(P0, &[FOREST])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS])
        .build();
    let before_ids: Vec<ObjectId> = s.objects.keys().copied().collect();
    let next = Scenario::new()
        .step(Step::End)
        .life(P1, 20)
        .battlefield_tapped(P1, &[SWAMP])
        .hand(P1, &[SAVANNAH_LIONS])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .add_to(&s);

    assert_eq!(next.turn.number, 4);
    assert_eq!(next.turn.step, Step::BeginningOfCombat);
    assert_eq!(next.priority, s.priority);
    assert_eq!(next.player(P1).life, 7);
    for id in &before_ids {
        assert_eq!(next.objects.get(id), s.objects.get(id));
    }
    assert_eq!(next.player(P1).hand.len(), 2);
    let swamp = next.find_all_on_battlefield(P1, &SWAMP);
    assert_eq!(swamp.len(), 1);
    assert!(next.object(swamp[0]).unwrap().tapped);
    assert!(!before_ids.contains(&swamp[0]));
    // Library cards go on the bottom.
    let lib = &next.player(P0).library;
    assert_eq!(next.object(lib[0]).unwrap().card.name, "Plains");
    assert_eq!(next.object(lib[1]).unwrap().card.name, "Mountain");
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Rule 700.1: cards a scenario puts into a graveyard "this turn" were put
/// there this turn, as the turn's history records it: "three or more cards
/// put into an opponent's graveyard from anywhere this turn" (Ravenous
/// Trap) counts them; cards placed there before this turn don't count.
#[test]
fn cards_put_into_a_graveyard_this_turn_are_in_the_turns_history() {
    let counter = CardDefinition::instant(OracleId::new("test-count"), "Count", "{0}").spell(
        vec![],
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .owned_by(ControllerFilter::Opponent),
                        ),
                ),
                n: 3,
            },
            Effect::gain_life(1),
        ),
    );
    for (this_turn, life) in [(true, 21), (false, 20)] {
        let mut sc = Scenario::new().card_in_hand(P0, counter.clone());
        sc = if this_turn {
            sc.graveyard_this_turn(P1, &[FOREST, FOREST, FOREST])
        } else {
            sc.graveyard(P1, &[FOREST, FOREST, FOREST])
        };
        let s = sc.build();
        let card = s.find_in_hand_named(P0, "Count").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).life, life, "this turn: {this_turn}");
    }
}
