//! Behaviour tests for the blue Mirrodin (MRD) cards.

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

/// Activates the ability `fragment` names, paid from the pool.
fn using(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// March of the Machines: a noncreature artifact is a creature of its mana
/// value; a zero dies.
#[test]
fn march_of_the_machines_wakes_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_INGOT, CHROME_MOX, ORNITHOPTER])
        .hand(P0, &[MARCH_OF_THE_MACHINES])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&go(&s, P0, &MARCH_OF_THE_MACHINES, vec![]));
    let ingot = on(&s, P0, &DARKSTEEL_INGOT);
    assert_eq!((s.power(ingot), s.toughness(ingot)), (Some(3), Some(3)));
    assert!(!has(&s, P0, &CHROME_MOX));
    let thopter = on(&s, P0, &ORNITHOPTER);
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(0), Some(2)));
}

/// Fatespinner: the opponent chooses, and skips every instance of it.
#[test]
fn fatespinner_lets_them_choose_what_to_skip() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[FATESPINNER])
        .hand(P1, &[ORNITHOPTER])
        .library(P1, &[FOREST; 4])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(queries::choice_labels(&s).len(), 3);
    assert_prompt_readable("Fatespinner", &s);
    let drew = |choice: usize| {
        let s = advance_until(&option(&s, P1, choice), |s| s.turn.step == Step::End);
        s.player(P1).hand.len() - 1
    };
    assert_eq!((drew(0), drew(1), drew(2)), (0, 1, 1));
}

/// Domineer enchants an artifact creature, nothing less.
#[test]
fn domineer_needs_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER, CHROME_MOX])
        .hand(P0, &[DOMINEER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let at = |c: &OracleId| {
        let target = vec![Target::Object(on(&s, P1, c))];
        try_cast(&s, P0, &DOMINEER, target, Payment::from_pool())
    };
    assert!(at(&HILL_GIANT).is_err() && at(&CHROME_MOX).is_err());
    assert!(has(
        &resolve_top(&at(&ORNITHOPTER).unwrap()),
        P0,
        &ORNITHOPTER
    ));
}

/// Quicksilver Elemental gains the target's activated abilities, and blue
/// mana pays for any color in them.
#[test]
fn quicksilver_elemental_borrows_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[QUICKSILVER_ELEMENTAL])
        .battlefield(P1, &[FLAYED_NIM])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let it = on(&s, P0, &QUICKSILVER_ELEMENTAL);
    let nim = vec![Target::Object(on(&s, P1, &FLAYED_NIM))];
    let s = resolve_top(&using(&s, P0, it, "gains all activated abilities", nim));
    let i = ability_index(&s, it, "Regenerate");
    assert!(activate(&s, P0, it, i, vec![], Payment::from_pool()).is_ok());
}

/// Shared Fate: a draw is a card from an opponent's library, exiled face
/// down, that its exiler may play.
#[test]
fn shared_fate_draws_from_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[SHARED_FATE])
        .hand(P0, &[SERUM_VISIONS])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &SERUM_VISIONS, vec![]));
    let s = keep_all(&s);
    assert!(s.player(P0).hand.is_empty());
    let card = s.exile[0];
    assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    let s = act(&s, GameAction::play_land(P0, card).build());
    assert!(has(&s, P0, &FOREST));
}
