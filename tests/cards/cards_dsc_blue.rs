//! Duskmourn: House of Horror Commander (DSC) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Answers a pending manifest dread by manifesting the first card looked at.
fn manifest_first(s: &GameState) -> GameState {
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    choose(s, *player, vec![looked[0]])
}

fn face_down(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.face_down)
        .map(|o| o.id)
        .collect()
}

/// A face-down 2/2 for P0: a test sorcery manifests the top card.
fn manifest_spell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-manifest"), "Test Manifest", "{0}")
        .spell(vec![], Effect::manifest_top(1))
}

fn cast_manifest(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Manifest").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// Glitch Interpreter: "When this creature enters, if you control no
/// face-down permanents, return this creature to its owner's hand and
/// manifest dread."
#[test]
fn glitch_interpreter_goes_back_to_hand_and_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[GLITCH_INTERPRETER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &GLITCH_INTERPRETER, vec![]);
    let s = manifest_first(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &GLITCH_INTERPRETER).is_some());
    assert_eq!(face_down(&s).len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Cast again with a face-down permanent, it doesn't trigger at all.
    let s = play(&s, P0, &GLITCH_INTERPRETER, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GLITCH_INTERPRETER).is_some());
}

/// Its ruling: gone from the battlefield as the ability resolves, you still
/// manifest dread; it isn't returned from the graveyard (rule 400.7).
#[test]
fn glitch_interpreter_killed_in_response_stays_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GLITCH_INTERPRETER, MURDER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = play(&s, P0, &GLITCH_INTERPRETER, vec![]);
    let it = bf(&s, P0, &GLITCH_INTERPRETER);
    let s = play(&s, P0, &MURDER, vec![Target::Object(it)]);
    let s = manifest_first(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &GLITCH_INTERPRETER).is_some());
    assert!(s.find_in_hand(P0, &GLITCH_INTERPRETER).is_none());
    assert_eq!(face_down(&s).len(), 1);
}

/// Glitch Interpreter: "Whenever one or more colorless creatures you control
/// deal combat damage to a player, draw a card": once for two of them, not
/// for a creature with a color.
#[test]
fn glitch_interpreter_draws_once_for_colorless_combat_damage() {
    let position = || {
        Scenario::new()
            .battlefield(
                P0,
                &[GLITCH_INTERPRETER, ORNITHOPTER, MEMNITE, GRIZZLY_BEARS],
            )
            .unknown_library(P0, 5)
            .step(Step::DeclareAttackers)
            .build()
    };
    let hit = |cards: &[OracleId]| {
        let s = position();
        let attackers: Vec<ObjectId> = cards.iter().map(|c| bf(&s, P0, c)).collect();
        let s = attack(&s, P0, &attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        s.stack.len()
    };
    assert_eq!(hit(&[MEMNITE, GRIZZLY_BEARS]), 1);
    assert_eq!(hit(&[GRIZZLY_BEARS]), 0);
    assert_eq!(hit(&[ORNITHOPTER]), 0, "no damage from 0 power");
}

/// They Came from the Pipes: "When this enchantment enters, manifest dread
/// twice. Whenever a face-down creature you control enters, draw a card."
#[test]
fn they_came_from_the_pipes_manifests_twice_and_draws_twice() {
    let s = Scenario::new()
        .hand(P0, &[THEY_CAME_FROM_THE_PIPES])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &THEY_CAME_FROM_THE_PIPES, vec![]));
    let s = manifest_first(&manifest_first(&s));
    assert_eq!(face_down(&s).len(), 2);
    assert_eq!(s.stack.len(), 2, "one trigger for each");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// A face-up creature, and an opponent's face-down one, draw nothing.
#[test]
fn they_came_from_the_pipes_ignores_face_up_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THEY_CAME_FROM_THE_PIPES])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, manifest_spell())
        .library(P0, &[ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = cast_manifest(&s);
    assert_eq!(s.stack.len(), 1);
}

/// Zimone's Hypothesis with a creature of each power 0 to 3; `counter_on`
/// gets the +1/+1 counter; `choice` 0 is odd, 1 even.
fn zimones_hypothesis(counter_on: Option<&OracleId>, choice: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ZIMONES_HYPOTHESIS])
        .battlefield(P0, &[ORNITHOPTER, MEMNITE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let on = counter_on.map(|c| s.find_on_battlefield(P1, c).unwrap());
    let s = play(&s, P0, &ZIMONES_HYPOTHESIS, vec![]);
    let s = choose(&s, P0, on.into_iter().collect());
    option(&s, P0, choice)
}

/// Zimone's Hypothesis: "Return each creature with power of the chosen
/// quality to its owner's hand. (Zero is even.)"
#[test]
fn zimones_hypothesis_returns_the_odd_or_the_even_powers() {
    let s = zimones_hypothesis(None, 0);
    assert!(s.find_in_hand(P0, &MEMNITE).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = zimones_hypothesis(None, 1);
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Zimone's Hypothesis: "You may put a +1/+1 counter on a creature. Then
/// ...": the counter makes the Bears' power odd.
#[test]
fn zimones_hypothesis_counts_the_counter() {
    let s = zimones_hypothesis(Some(&GRIZZLY_BEARS), 0);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = zimones_hypothesis(Some(&GRIZZLY_BEARS), 1);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
}

fn stun() -> CounterKind {
    CounterKind::Named("stun".into())
}

fn stunned(s: &GameState, id: ObjectId) -> (bool, u32) {
    let o = s.object(id).unwrap();
    (o.tapped, o.counter(&stun()))
}

/// Fear of Sleep Paralysis: its own entering taps and stuns a creature, and
/// so does another enchantment's; an artifact's doesn't, and choosing no
/// creature is allowed.
#[test]
fn fear_of_sleep_paralysis_stuns_for_itself_and_other_enchantments() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FEAR_OF_SLEEP_PARALYSIS, LEYLINE_OF_HOPE, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &FEAR_OF_SLEEP_PARALYSIS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(stunned(&s, bears), (true, 1));
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = play(&s, P0, &LEYLINE_OF_HOPE, vec![]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(stunned(&none, bears), (true, 1));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(stunned(&s, bears), (true, 2));
}

/// Fear of Sleep Paralysis: fully unlocking a Room triggers it too.
#[test]
fn fear_of_sleep_paralysis_triggers_on_a_fully_unlocked_room() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FEAR_OF_SLEEP_PARALYSIS, SURGICAL_SUITE_HOSPITAL_ROOM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Right])
        .build();
    let room = bf(&s, P0, &SURGICAL_SUITE_HOSPITAL_ROOM);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(stunned(&s, bears), (true, 1));
}

/// Fear of Sleep Paralysis: an opponent's stunned permanent doesn't untap
/// and keeps its counter, in their untap step and by an effect (ruling); its
/// controller's own loses the counter as usual.
#[test]
fn fear_of_sleep_paralysis_keeps_stun_counters_on_opponents_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FEAR_OF_SLEEP_PARALYSIS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, stun(), 1)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, stun(), 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(stunned(&s, mine), (true, 0));
    assert_eq!(stunned(&s, theirs), (true, 1));
}
