//! A spell exiled, then put back onto the stack from exile as a copy of the
//! spell it was (rules 707.10, 400.7; Ertai's Meddling and its rulings).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Exile target spell. Its controller puts it onto the stack as a copy of
/// the original spell."
fn meddle() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-meddle"), "Meddle", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::ExileRememberingSpell(Objects::Target(0)).named("exiled"),
            Effect::PutOnStackAsRememberedSpell {
                card: Objects::named("exiled"),
                player: PlayerRef::ControllerOfTarget(0),
            },
        ]),
    )
}

/// "Whenever a player casts a spell, you gain 1 life."
fn watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

/// Meddle cast on the top spell of the stack and resolved.
fn meddled(s: &GameState) -> GameState {
    let spell = s.stack.last().unwrap().source_object();
    let card = s.find_in_hand_named(P0, "Meddle").unwrap();
    resolve_top(&cast_from(s, P0, card, vec![Target::Object(spell)], Payment::default()).unwrap())
}

/// Rules 707.10 / 601.2b-c: every choice made for the spell comes back with
/// it (X, targets), under its controller; it isn't cast, and its card goes
/// to the graveyard as it resolves.
#[test]
fn rule_707_10_the_choices_made_for_the_spell_are_kept() {
    let blaze = CardDefinition::sorcery(OracleId::new("test-blaze"), "Blaze", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::X,
        },
    );
    let s = Scenario::new()
        .permanent(P1, watcher())
        .card_in_hand(P0, blaze)
        .card_in_hand(P0, meddle())
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Blaze").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .x(3)
            .build(),
    );
    let s = resolve_top(&s); // The watcher's trigger.
    assert_eq!(s.player(P1).life, 21);
    let spell = s.find_in_hand_named(P0, "Meddle").unwrap();
    let blaze = s.stack[0].source_object();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(blaze)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 22, "Meddle's cast alone");
    assert_eq!(s.stack.len(), 1);
    let back = s.stack[0].source_object();
    assert_ne!(back, blaze, "a new object (400.7)");
    assert_eq!(s.stack[0].controller, P0);
    assert!(s.exile.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard_named(P0, "Blaze").is_some());
}

/// Rule 608.3a: a permanent spell put back is the card itself, and becomes
/// the permanent, not a token.
#[test]
fn rule_608_3a_a_permanent_spell_put_back_becomes_the_permanent() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, meddle())
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&meddled(&s));
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bear).unwrap().card.is_token);
    assert!(s.exile.is_empty());
}

/// Rule 702.34a: a spell cast with flashback remembers that its flashback
/// cost was paid, and is exiled as it leaves the stack.
#[test]
fn rule_702_34a_a_flashback_spell_put_back_is_still_exiled() {
    let think = CardDefinition::sorcery(OracleId::new("test-think"), "Think", "{0}")
        .with_ability(Ability::flashback("{0}"))
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .card_in_graveyard(P0, think)
        .card_in_hand(P0, meddle())
        .build();
    let card = s.find_in_graveyard_named(P0, "Think").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&meddled(&s));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_graveyard_named(P0, "Think").is_none());
}

/// Rules 707.10a / 704.5e: a copy of a spell has no card: it ceases to
/// exist as it's exiled, and nothing is put back.
#[test]
fn rule_707_10a_a_copy_of_a_spell_isnt_put_back() {
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::copy_spell(Objects::Target(0)),
    );
    let think = CardDefinition::instant(OracleId::new("test-think"), "Think", "{0}")
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .card_in_hand(P0, think)
        .card_in_hand(P0, twin)
        .card_in_hand(P0, meddle())
        .build();
    let card = s.find_in_hand_named(P0, "Think").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::default()).unwrap();
    let spell = s.stack[0].source_object();
    let twin = s.find_in_hand_named(P0, "Twin").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            twin,
            vec![Target::Object(spell)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = meddled(&s);
    assert_eq!(s.stack.len(), 1, "only the original is left");
    assert!(s.exile.is_empty());
    assert_eq!(resolve_stack(&s).player(P0).life, 22);
}

/// Rules 708.2a / 707.2: a face-down spell put back is a copy of it: a 2/2
/// creature with no name, text or mana cost, and it's face up.
#[test]
fn rule_708_2a_a_face_down_spell_comes_back_face_up_with_nothing_on_it() {
    let hidden = CardDefinition::creature(
        OracleId::new("test-hidden"),
        "Hidden",
        "{4}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(Ability::morph("{G}"));
    let s = Scenario::new()
        .card_in_hand(P0, hidden)
        .card_in_hand(P0, meddle())
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Hidden").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Morph),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&meddled(&s));
    let id = s.battlefield[0];
    let c = s.characteristics(id).unwrap();
    assert_eq!(
        (c.name.as_str(), c.power, c.toughness),
        ("", Some(2), Some(2))
    );
    assert!(c.abilities.is_empty() && c.subtypes.is_empty());
    assert!(!s.object(id).unwrap().face_down);
}
