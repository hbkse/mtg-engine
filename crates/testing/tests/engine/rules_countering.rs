//! Countering spells (rule 701.6a): where a countered spell's card goes
//! when an effect replaces its trip to the graveyard (614.1a), and copying
//! the spell countered this way (707.10, 608.2h).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// P0 casts Lava Spike at P1 and passes; P1, with `blue` mana, holds `counter`.
fn spike_then(counter: &OracleId, blue: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, blue)
        .hand(P0, &[LAVA_SPIKE])
        .hand(P1, std::slice::from_ref(counter))
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spike = s.stack[0].source_object();
    (act(&s, GameAction::pass(P0)), spike)
}

/// Rule 202.3e: on the stack, X in a spell's mana cost is the number chosen
/// for it: "counter target spell with mana value 2 or less" can't target
/// Blaze ({X}{R}) cast with X = 3, but can with X = 1.
#[test]
fn a_spells_mana_value_on_the_stack_counts_its_x() {
    let negate = CardDefinition::instant(OracleId::new("small-counter"), "Small Counter", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(2))],
            Effect::counter(0),
        );
    for (x, legal) in [(3, false), (1, true)] {
        let s = Scenario::new()
            .mana(P0, ManaType::Red, 4)
            .hand(P0, &[BLAZE])
            .card_in_hand(P1, negate.clone())
            .build();
        let blaze = s.find_in_hand(P0, &BLAZE).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, blaze)
                .x(x)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
        );
        let spell = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P0));
        let tried = try_cast(
            &s,
            P1,
            &OracleId::new("small-counter"),
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        assert_eq!(tried.is_ok(), legal, "X = {x}");
    }
}

#[test]
fn a_countered_spell_goes_on_top_of_its_owners_library_instead() {
    // Rule 614.1a: Memory Lapse.
    let (s, spike) = spike_then(&MEMORY_LAPSE, 2);
    let s = cast(
        &s,
        P1,
        &MEMORY_LAPSE,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(LAVA_SPIKE));
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn a_countered_creature_spell_enters_under_the_counterers_control_instead() {
    // Rule 614.1a: Desertion puts an artifact or creature spell onto the
    // battlefield under its controller's control; others go to the
    // graveyard as usual.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 5)
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[DESERTION])
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DESERTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());

    let (s, spike) = spike_then(&DESERTION, 5);
    let s = cast(
        &s,
        P1,
        &DESERTION,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn the_spell_countered_this_way_can_be_copied() {
    // Rules 707.10 / 608.2h: Psychic Rebuttal with spell mastery copies the
    // countered Lava Spike, as it last existed, and may retarget it.
    let (s, spike) = spike_then(&PSYCHIC_REBUTTAL, 2);
    let s = Scenario::new()
        .graveyard(P1, &[LAVA_SPIKE, LIGHTNING_BOLT])
        .add_to(&s);
    let s = cast(
        &s,
        P1,
        &PSYCHIC_REBUTTAL,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P1, 1);
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1, "the copy is on the stack");
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);

    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 603.10e / 707.10: "whenever a spell ... is countered" is judged by
/// the spell as it was on the stack: a copy counts too, though its
/// controller didn't cast it.
#[test]
fn rule_603_10e_a_countered_copy_was_a_spell_not_cast() {
    let watcher = || {
        let gain = |filter: ObjectFilter, life| {
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::SpellCountered).object(filter)),
                vec![],
                Effect::gain_life(life),
            )
            .with_text("Whenever a spell of yours is countered, you gain life.")
        };
        let yours = ObjectFilter::spell;
        CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
            .with_ability(gain(yours().you_control(), 1))
            .with_ability(gain(yours().cast_by(ControllerFilter::You), 10))
    };
    let (s, spike) = spike_then(&PSYCHIC_REBUTTAL, 2);
    let s = Scenario::new()
        .permanent(P0, watcher())
        .permanent(P1, watcher())
        .graveyard(P1, &[LAVA_SPIKE, LIGHTNING_BOLT])
        .hand(P0, &[COUNTERSPELL])
        .mana(P0, ManaType::Blue, 2)
        .add_to(&s);
    let s = cast(
        &s,
        P1,
        &PSYCHIC_REBUTTAL,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = choose_targets(
        &option(&resolve_top(&s), P1, 1),
        P1,
        vec![Target::Player(P0)],
    );
    // The two triggers for the Lava Spike that was cast are on the stack
    // above the copy.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (31, 20));
    let copy = s.stack[0].source_object();
    let s = if s.priority == Some(P0) {
        s
    } else {
        act(&s, GameAction::pass(P1))
    };
    let s = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (31, 21));
}

/// Passes until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// "Counter target spell. If that spell is countered this way, put it into
/// its owner's hand instead of into that player's graveyard. Draw a card."
fn test_remand() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-remand"), "Test Remand", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::CounterInstead {
                target: 0,
                spells: ObjectFilter::spell(),
                to: mtg_engine::effect::CounteredDestination::OwnersHand,
            },
            Effect::draw(1),
        ]),
    )
}

/// Rules 701.6a / 614.1a: a spell countered this way goes to its owner's
/// hand instead of the graveyard.
#[test]
fn rule_701_6a_a_countered_spell_goes_to_its_owners_hand_instead() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LAVA_SPIKE])
        .library(P1, &[FOREST])
        .card_in_hand(P1, test_remand())
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spike = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-remand"),
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &LAVA_SPIKE).is_some());
    assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_none());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).hand.len(), 1, "drew a card");
}

/// Rules 702.34a / 616.1: a flashback spell countered this way is still
/// exiled (flashback's replacement applies wherever it would go).
#[test]
fn rule_702_34a_a_flashback_spell_countered_to_hand_is_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .card_in_hand(P1, test_remand())
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&islands)
    };
    let s = cast_from(&s, P0, card, vec![], payment).unwrap();
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-remand"),
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &THINK_TWICE).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(THINK_TWICE))
    );
    assert_eq!(s.player(P1).hand.len(), 1, "drew a card");
}

/// "If a spell or ability you control would counter a spell, instead exile
/// that spell and you may play that card without paying its mana cost."
fn test_guile() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-guile"), "Test Guile", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::SpellCountered {
                by: Who::You,
                what: ObjectFilter::spell(),
                by_spell: None,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::exile(Objects::Triggering).named("exiled"),
                Effect::may_cast(Objects::named("exiled"), true),
            ]))),
        }),
    )
}

/// "Counter target spell. Draw a card."
fn test_counter_and_draw() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-cancel"), "Test Cancel", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}

/// P0 casts Grizzly Bears; P1 counters it with Test Cancel, which resolves.
fn counter_bears(sc: Scenario) -> GameState {
    let s = sc
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .card_in_hand(P1, test_counter_and_draw())
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-cancel"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

fn exiled_bears(s: &GameState) -> Option<ObjectId> {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
}

/// Rule 614.1a: "if a spell or ability you control would counter a spell,
/// instead exile that spell and you may play that card": the spell is
/// exiled, never countered (Guile ruling); the replacement's controller may
/// cast the card for free while the countering spell resolves, which then
/// goes on (it draws).
#[test]
fn rule_614_1a_countering_a_spell_replaced_by_exiling_it() {
    let s = counter_bears(Scenario::new().permanent(P1, test_guile()));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let card = exiled_bears(&s).expect("exiled");
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::SpellCountered { .. })),
        "never countered"
    );
    let s = cast_from(
        &s,
        P1,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 1, "the counterspell went on: drew");
    let bears = s
        .find_on_battlefield(P1, &GRIZZLY_BEARS)
        .expect("P1 cast it");
    assert_eq!(s.object(bears).unwrap().owner, P0);
}

/// Guile ruling: casting it is optional; declined, the card stays exiled.
#[test]
fn rule_614_1a_the_exiled_card_may_stay_exiled() {
    let s = counter_bears(Scenario::new().permanent(P1, test_guile()));
    let s = option(&s, P1, 0);
    let s = settle(&s);
    assert!(exiled_bears(&s).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// The replacement applies only to spells and abilities its controller
/// controls: an opponent's Guile leaves the countering alone.
#[test]
fn rule_614_1a_an_opponents_counter_replacement_doesnt_apply() {
    let s = counter_bears(Scenario::new().permanent(P0, test_guile()));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
}

/// Guile ruling: a spell that can't be countered isn't countered, so the
/// replacement doesn't apply: it stays on the stack.
#[test]
fn rule_614_1a_an_uncounterable_spell_isnt_exiled() {
    let shield = CardDefinition::enchantment(OracleId::new("test-shield"), "Test Shield", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell(),
        )));
    let s = counter_bears(
        Scenario::new()
            .permanent(P0, shield)
            .permanent(P1, test_guile()),
    );
    assert_eq!(s.stack.len(), 1, "the Bears are still on the stack");
    assert!(s.pending.is_none());
}

/// Hinder: the countered card goes to the top or the bottom of its owner's
/// library, as Hinder's controller chooses (rules 701.6a, 614.1a).
#[test]
fn a_countered_card_goes_to_the_chosen_end_of_the_library() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[HINDER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = Target::Object(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &HINDER, vec![bears], Payment::from_pool());
    let s = resolve_top(&s);
    for (choice, top) in [(0, true), (1, false)] {
        let s = option(&s, P1, choice);
        assert!(s.stack.is_empty() && s.player(P0).graveyard.is_empty());
        let library = &s.player(P0).library;
        assert_eq!(library.len(), 3);
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let end = if top { library.last() } else { library.first() };
        let other = if top { library.first() } else { library.last() };
        assert!(end == Some(&bears) || other == Some(&bears));
        let s = act(&s, GameAction::pass(s.priority.unwrap()));
        assert_state_readable("hinder", &s);
    }
}

/// Whether `Condition::WouldResolvingCause` says that a spell of P0's doing
/// `effect` would, resolved now, destroy the creature P1 controls. `lands`:
/// P1's untapped Islands. Looking changes nothing.
fn would_destroy_theirs(effect: Effect, lands: usize) -> bool {
    let spell =
        CardDefinition::sorcery(OracleId::new("test-doom"), "Doom", "{0}").spell(vec![], effect);
    let asks = Condition::WouldResolvingCause {
        spell: Objects::Target(0),
        event: Box::new(
            EventFilter::new(EventKind::Destroyed)
                .object(ObjectFilter::creature().you_control())
                .with(EventPredicate::CauseControlledBy(Who::Any)),
        ),
    };
    let asking = CardDefinition::instant(OracleId::new("test-look-ahead"), "Look Ahead", "{0}")
        .spell(
            vec![TargetSpec::spell()],
            Effect::when(asks, Effect::gain_life(1)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .card_in_hand(P1, asking)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &vec![ISLAND; lands])
        .unknown_library(P0, 5)
        .build();
    let cast_named = |s: &GameState, player, name, targets| {
        let card = s.find_in_hand_named(player, name).unwrap();
        cast_from(s, player, card, targets, Payment::default()).unwrap()
    };
    let s = cast_named(&s, P0, "Doom", vec![]);
    let doom = Target::Object(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Look Ahead", vec![doom]);
    let after = resolve_top(&s);
    assert_eq!(after.pending, None);
    assert_eq!(after.stack.len(), 1);
    assert_eq!(after.battlefield, s.battlefield);
    assert_eq!(after.rng, s.rng);
    assert_eq!(after.player(P0).library, s.player(P0).library);
    after.player(P1).life == 21
}

/// "If it would [do something]", about a spell: whatever is chosen while it
/// resolves, whoever pays and however its coins and dice fall, not only if
/// it goes one way.
#[test]
fn what_a_spell_would_do_is_what_it_does_however_it_goes() {
    let doom = || Effect::Destroy(Objects::Matching(ObjectFilter::creature()));
    let gain = || Effect::gain_life(1);
    let may = |effect: Effect| Effect::Optional {
        effect: Box::new(effect),
    };
    assert!(would_destroy_theirs(doom(), 0));
    assert!(!would_destroy_theirs(gain(), 0));
    // Choices and random picks that change nothing about it.
    for first in [
        Effect::scry(2),
        may(gain()),
        Effect::flip_coin(Some(gain()), None),
        Effect::draw(2),
    ] {
        assert!(would_destroy_theirs(Effect::seq(vec![first, doom()]), 0));
        assert!(!would_destroy_theirs(
            Effect::seq(vec![Effect::scry(2), gain()]),
            0
        ));
    }
    // One way it doesn't.
    assert!(!would_destroy_theirs(may(doom()), 0));
    assert!(!would_destroy_theirs(
        Effect::flip_coin(Some(doom()), None),
        0
    ));
    assert!(!would_destroy_theirs(
        Effect::flip_coin(None, Some(doom())),
        0
    ));
    assert!(would_destroy_theirs(
        Effect::flip_coin(Some(doom()), Some(doom())),
        0
    ));
    // The way out after a coin: a choice only one side of it offers.
    assert!(!would_destroy_theirs(
        Effect::flip_coin(Some(doom()), Some(may(doom()))),
        0
    ));
    // "Unless that player pays {2}": only someone who can pay has a way out.
    let unless = || Effect::PayOrElse {
        payer: PlayerRef::EachOpponent,
        cost: ResolutionCost::Mana {
            mana: ManaCost::parse("{2}").unwrap(),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(doom())),
    };
    assert!(would_destroy_theirs(unless(), 1));
    assert!(!would_destroy_theirs(unless(), 2));
}
