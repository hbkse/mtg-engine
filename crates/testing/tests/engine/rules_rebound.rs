//! Rebound (rule 702.88): an instant or sorcery with it, cast from hand, is
//! exiled as it resolves and may be cast from exile without paying its mana
//! cost at the beginning of its controller's next upkeep; an effect may
//! give it to a spell ("it gains rebound").

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// An instant "You gain 3 life", with rebound if `rebound`.
fn life_instant(rebound: bool) -> CardDefinition {
    let card = CardDefinition::instant(
        OracleId::new(format!("test-rebound-{rebound}")),
        "Test Rebound Instant",
        "{0}",
    )
    .spell(vec![], Effect::gain_life(3));
    if rebound {
        card.with_keywords(&[Keyword::Rebound])
    } else {
        card
    }
}

fn in_exile(s: &GameState) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == "Test Rebound Instant")
}

fn cast_instant(s: &GameState) -> GameState {
    let card = s.find_in_hand_named(P0, "Test Rebound Instant").unwrap();
    cast_from(s, P0, card, vec![], Payment::default()).unwrap()
}

/// The rebound cast offered at the beginning of P0's next upkeep.
fn rebound_offer(s: &GameState) -> (GameState, ObjectId) {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1, "the rebound trigger");
    let s = resolve_top(&s);
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice:
                EffectChoice::CastIfAble {
                    card,
                    free: true,
                    optional: true,
                    ..
                },
            ..
        }) if *player == P0 => *card,
        other => panic!("expected the rebound cast, got {other:?}"),
    };
    (s, card)
}

/// Rule 702.88a: cast from hand, the spell is exiled instead of going to
/// the graveyard as it resolves; at the beginning of its controller's next
/// upkeep they may cast it from exile without paying its mana cost, and
/// that time (not cast from a hand) it goes to the graveyard.
#[test]
fn rebound_exiles_the_spell_and_casts_it_again_next_upkeep() {
    let s = Scenario::new()
        .card_in_hand(P0, life_instant(true))
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast_instant(&s));
    assert_eq!(s.player(P0).life, 23);
    assert!(in_exile(&s));
    assert!(s.player(P0).graveyard.is_empty());

    let (s, card) = rebound_offer(&s);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).graveyard.len(), 1, "no rebound from exile");
    assert!(s.delayed_triggers.is_empty());
}

/// Rule 702.88a: the cast is optional; declined, the card stays in exile.
#[test]
fn rebound_cast_may_be_declined() {
    let s = Scenario::new()
        .card_in_hand(P0, life_instant(true))
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast_instant(&s));
    let (s, _) = rebound_offer(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 23);
    assert!(in_exile(&s));
}

/// Rules 702.88a / 113.6: rebound works only on the stack as the spell
/// resolves: an effect that gives a spell rebound ("whenever you cast an
/// instant spell from your hand, it gains rebound") makes it rebound; the
/// same spell without it goes to the graveyard.
#[test]
fn a_spell_that_gains_rebound_rebounds() {
    let giver = CardDefinition::enchantment(
        OracleId::new("test-rebound-giver"),
        "Test Rebound Giver",
        "{0}",
    )
    .with_ability(Ability::triggered(
        Trigger::casts(
            Who::You,
            ObjectFilter::spell()
                .with_type(CardType::Instant)
                .cast_from_hand(),
        ),
        vec![],
        Effect::gain_keyword(Objects::Triggering, Keyword::Rebound),
    ));
    let plain = Scenario::new()
        .card_in_hand(P0, life_instant(false))
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast_instant(&plain));
    assert_eq!(s.player(P0).graveyard.len(), 1, "no rebound");

    let s = Scenario::new()
        .permanent(P0, giver)
        .card_in_hand(P0, life_instant(false))
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = cast_instant(&s);
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    assert!(in_exile(&s));
    // The card doesn't say it, so the engine does.
    let waiting = queries::effects_view(&s, Some(P0));
    let waiting: Vec<&str> = waiting.iter().map(|e| e.text.as_str()).collect();
    assert_eq!(
        waiting,
        [
            "At the beginning of your next upkeep step, you may cast it without paying its mana cost."
        ]
    );
    let (s, card) = rebound_offer(&s);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 26);
}

/// Rule 702.88a: "if this spell was cast from your hand": a player who took
/// the spell from the one who cast it didn't have it in hand, so it goes to
/// its owner's graveyard.
#[test]
fn a_spell_taken_from_its_caster_doesnt_rebound() {
    let hijack = CardDefinition::instant(OracleId::new("test-hijack"), "Hijack", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, life_instant(true))
        .card_in_hand(P1, hijack)
        .build();
    let s = cast_instant(&s);
    let spell = Target::Object(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P0));
    let hijack = s.find_in_hand_named(P1, "Hijack").unwrap();
    let s = cast_from(&s, P1, hijack, vec![spell], Payment::default()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 23);
    assert!(!in_exile(&s));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}
