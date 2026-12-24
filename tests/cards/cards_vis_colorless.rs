//! Behaviour tests for the colorless Visions (VIS) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The upkeep of turn `turn`, from the end step before it.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Sands of Time: no untap steps; at each upkeep that player's artifacts,
/// creatures and lands swap tapped for untapped, all at once.
#[test]
fn sands_of_time_toggles_at_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[SANDS_OF_TIME])
        .battlefield(P1, &[FOREST, FOREST, HILL_GIANT, GLORIOUS_ANTHEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forests = s.permanents_controlled_by(P1)[..2].to_vec();
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, forests[0], 0, vec![], Payment::default()).unwrap();
    let up = upkeep_of(&s, 3);
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    assert!(tapped(&up, forests[0]), "no untap step");
    let s = resolve_stack(&up);
    assert!(!tapped(&s, forests[0]) && tapped(&s, forests[1]));
    assert!(tapped(&s, s.find_on_battlefield(P1, &HILL_GIANT).unwrap()));
    assert!(!tapped(
        &s,
        s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap()
    ));
    assert!(!tapped(
        &s,
        s.find_on_battlefield(P0, &SANDS_OF_TIME).unwrap()
    ));
}

/// Phyrexian Marauder: X counters, no blocking, and {1} a counter to attack.
#[test]
fn phyrexian_marauder_pays_to_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHYREXIAN_MARAUDER, FOREST, FOREST])
        .counters(P0, &PHYREXIAN_MARAUDER, CounterKind::PlusOnePlusOne, 2)
        .build();
    let it = s.find_on_battlefield(P0, &PHYREXIAN_MARAUDER).unwrap();
    let forests = s.permanents_controlled_by(P0)[1..].to_vec();
    let go = |lands: &[ObjectId]| {
        let action = GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: it,
                target: AttackTarget::Player(P1),
            }],
        )
        .payment(Payment::tap(lands))
        .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(go(&forests[..1]).is_err());
    assert!(go(&forests).is_ok());
}

/// Iron-Heart Chimera: sacrificed, a +2/+2 counter and vigilance for good.
#[test]
fn iron_heart_chimera_joins_another() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_HEART_CHIMERA, LEAD_BELLY_CHIMERA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let it = s.find_on_battlefield(P0, &IRON_HEART_CHIMERA).unwrap();
    let other = s.find_on_battlefield(P0, &LEAD_BELLY_CHIMERA).unwrap();
    let i = ability_index(&s, it, "Sacrifice this creature");
    let s = activate(
        &s,
        P0,
        it,
        i,
        vec![Target::Object(other)],
        Payment::default(),
    )
    .unwrap();
    let s = upkeep_of(&resolve_top(&s), 3);
    assert_eq!((s.power(other), s.toughness(other)), (Some(4), Some(4)));
    assert!(s.has_keyword(other, Keyword::Vigilance));
}

/// Isochron Scepter, with Shock imprinted, casts its copy of the card in
/// exile: the state with that copy on the stack.
fn shock_copy(s: &GameState) -> GameState {
    let s = use_ability(s, P0, &ISOCHRON_SCEPTER, "copy the exiled card", vec![]).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap()
}

/// Juju Bubble: a copy of a card isn't a card (108.2), so casting one isn't
/// playing a card; a land or a spell card is.
#[test]
fn juju_bubble_bursts_for_cards_only() {
    let s = Scenario::new()
        .hand(P0, &[JUJU_BUBBLE, ISOCHRON_SCEPTER, SHOCK, SHOCK, FOREST])
        .mana(P0, ManaType::Red, 6)
        .build();
    let gone = |s: &GameState| s.find_on_battlefield(P0, &JUJU_BUBBLE).is_none();
    let bubble = play(&s, P0, &JUJU_BUBBLE, vec![]);
    assert!(gone(&resolve_stack(&play_land(&bubble, P0, &FOREST))));
    let shock = play(&bubble, P0, &SHOCK, vec![Target::Player(P1)]);
    assert!(gone(&resolve_stack(&shock)));
    // The Scepter first, as casting it is playing a card.
    let s = resolve_top(&play(&s, P0, &ISOCHRON_SCEPTER, vec![]));
    let imprinted = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = play(&choose(&s, P0, vec![imprinted]), P0, &JUJU_BUBBLE, vec![]);
    let s = resolve_stack(&shock_copy(&s));
    assert_eq!(s.player(P1).life, 18);
    assert!(!gone(&s));
}
