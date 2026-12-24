//! Behaviour tests for the red Darksteel (DST) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

#[test]
fn savage_beating_only_during_combat_on_your_turn() {
    let at = |active: PlayerId, step: Step| {
        let s = Scenario::new()
            .active_player(active)
            .step(step)
            .hand(P0, &[SAVAGE_BEATING])
            .mana(P0, ManaType::Red, 7)
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let card = s.find_in_hand(P0, &SAVAGE_BEATING).unwrap();
        let action = GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(at(P0, Step::PrecombatMain).is_err());
    assert!(at(P1, Step::BeginningOfCombat).is_err());
    assert!(at(P0, Step::BeginningOfCombat).is_ok());
}

#[test]
fn savage_beating_entwined_gives_a_second_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SAVAGE_BEATING])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = Scenario::new().mana(P0, ManaType::Red, 7).add_to(&s);
    let card = s.find_in_hand(P0, &SAVAGE_BEATING).unwrap();
    let action = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .payment(Payment::from_pool())
        .build();
    let s = resolve_top(&act(&s, action));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
    // The next phase is the additional combat phase.
    let s = advance_until(&s, |s| s.turn.step != Step::EndOfCombat);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
}

/// Unforge: 2 damage to the creature the Equipment was on, none otherwise.
#[test]
fn unforge_hurts_the_bearer() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &VULSHOK_MORNINGSTAR, P1, &GRIZZLY_BEARS)
        .hand(P0, &[UNFORGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let star = Target::Object(on(&s, P1, &VULSHOK_MORNINGSTAR));
    let s = resolve_top(&go(&s, P0, &UNFORGE, vec![star]));
    assert!(s.battlefield.is_empty());
}

/// Flamebreak: a creature it damaged can't regenerate this turn.
#[test]
fn flamebreak_stops_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAYED_NIM])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FLAMEBREAK])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let nim = on(&s, P0, &FLAYED_NIM);
    let i = ability_index(&s, nim, "Regenerate");
    let s = resolve_top(&activate(&s, P0, nim, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&go(&s, P0, &FLAMEBREAK, vec![]));
    assert!(!has(&s, P0, &FLAYED_NIM) && has(&s, P1, &SERRA_ANGEL));
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

/// Tears of Rage counts every attacker and sacrifices them at the end step.
#[test]
fn tears_of_rage_pumps_and_sacrifices_the_attackers() {
    let s = Scenario::new()
        .hand(P0, &[TEARS_OF_RAGE])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[MOUNTAIN; 4])
        .build();
    let lands: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|o| face_name(&s, *o) == "Mountain")
        .collect();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&to_declare_attackers(&s), P0, &[giant, bears], P1);
    let s = resolve_top(&cast(&s, P0, &TEARS_OF_RAGE, vec![], Payment::tap(&lands)));
    assert_eq!((s.power(giant), s.power(bears)), (Some(5), Some(4)));
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(!has(&s, P0, &HILL_GIANT) && !has(&s, P0, &GRIZZLY_BEARS));
    assert!(has(&s, P0, &SAVANNAH_LIONS));
}
