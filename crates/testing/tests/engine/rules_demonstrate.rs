//! Demonstrate (rule 702.144): its controller may copy the spell, and if
//! they do an opponent copies it too, each with targets of their own.

use crate::common::*;
use mtg_engine::*;

/// A sorcery: "This spell deals 2 damage to any target. Demonstrate".
fn lesson() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-lesson"), "Test Lesson", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(Ability::demonstrate())
}

fn cast_lesson(extra: Option<CardDefinition>) -> GameState {
    let mut scenario = Scenario::new().card_in_hand(P0, lesson());
    if let Some(card) = extra {
        scenario = scenario.card_in_hand(P1, card);
    }
    let s = scenario.build();
    let card = s.find_in_hand_named(P0, "Test Lesson").unwrap();
    cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap()
}

fn new_targets(s: &GameState, player: PlayerId, to: PlayerId) -> GameState {
    assert!(
        matches!(&s.pending, Some(Decision::EffectChoice { player: p, choice: EffectChoice::NewTargets { copy: true, .. }, .. }) if *p == player),
        "{:?}",
        s.pending
    );
    choose_targets(s, player, vec![Target::Player(to)])
}

/// Rule 702.144a: you copy it first, then the opponent, who controls their
/// copy and chooses its targets; so theirs resolves first.
#[test]
fn demonstrate_copies_for_you_and_an_opponent() {
    let s = resolve_top(&cast_lesson(None));
    let s = option(&s, P0, 1);
    let s = new_targets(&s, P0, P1);
    let s = new_targets(&s, P1, P0);
    assert_eq!(
        s.stack.iter().map(|e| e.controller).collect::<Vec<_>>(),
        [P0, P0, P1],
        "the spell, your copy, the opponent's"
    );
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 16));
}

/// Rule 702.144a: the opponent copies it only "if you copy the spell".
#[test]
fn demonstrate_declined_copies_for_nobody() {
    let s = resolve_top(&cast_lesson(None));
    let s = option(&s, P0, 0);
    assert_eq!(s.pending, None);
    assert_eq!(s.stack.len(), 1, "only the spell");
}

/// Rule 608.2h: the spell countered in response is still copied, for both.
#[test]
fn demonstrate_copies_a_spell_that_was_countered() {
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Test Counter", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = cast_lesson(Some(counter));
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Counter").unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "only the demonstrate trigger");
    let s = option(&resolve_top(&s), P0, 1);
    let s = new_targets(&new_targets(&s, P0, P1), P1, P0);
    assert_eq!(s.stack.len(), 2, "both copies");
}

/// Rule 610.5: "[Spells] you cast have demonstrate" grants it as the spell
/// is cast, in time to trigger.
#[test]
fn demonstrate_can_be_granted() {
    let teacher = CardDefinition::enchantment(OracleId::new("test-teacher"), "Test Teacher", "{0}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Sorcery),
            ability: Box::new(Ability::demonstrate()),
        }));
    let plain = CardDefinition::sorcery(OracleId::new("test-plain"), "Test Plain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, teacher)
        .card_in_hand(P0, plain)
        .build();
    let card = s.find_in_hand_named(P0, "Test Plain").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let mut s = option(&resolve_top(&s), P0, 1);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 21));
}
