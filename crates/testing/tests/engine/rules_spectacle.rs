//! Spectacle (rule 702.137): "You may pay [cost] rather than pay this
//! spell's mana cost if an opponent lost life this turn" (an alternative
//! cost, 118.9, paid by 601.2b and 601.2f-h).

use crate::common::*;
use mtg_engine::*;

/// "Test Skewer" {2}{R} sorcery, spectacle {R}: 3 damage to any target;
/// as a permanent-free check of "if its spectacle cost was paid", it also
/// gains you 5 life then.
fn skewer() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-skewer"), "Test Skewer", "{2}{R}")
        .with_ability(Ability::spectacle("{R}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(3, 0),
                Effect::when(Condition::spectacle_cost_paid(), Effect::gain_life(5)),
            ]),
        )
}

/// "Test Bleed" {0} instant: each opponent loses `n` life, then gains
/// `gain` life.
fn bleed(n: i32, gain: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-bleed"), "Test Bleed", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(n),
            },
            Effect::GainLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(gain),
            },
        ]),
    )
}

fn spectacle() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

fn position(bleed_first: Option<(i32, i32)>) -> GameState {
    let mut sc = Scenario::new()
        .card_in_hand(P0, skewer())
        .mana(P0, ManaType::Red, 1);
    if let Some((n, gain)) = bleed_first {
        sc = sc.card_in_hand(P0, bleed(n, gain));
    }
    let s = sc.build();
    if bleed_first.is_none() {
        return s;
    }
    let card = s.find_in_hand_named(P0, "Test Bleed").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

fn cast_skewer(s: &GameState, payment: Payment) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand_named(P0, "Test Skewer").unwrap();
    cast_from(s, P0, card, vec![Target::Player(P1)], payment)
}

/// Rule 702.137a: without an opponent's life loss this turn, the
/// spectacle cost isn't available (and {R} doesn't pay {2}{R}).
#[test]
fn rule_702_137a_spectacle_needs_an_opponent_to_have_lost_life() {
    let s = position(None);
    assert!(cast_skewer(&s, spectacle()).is_err());
    assert!(cast_skewer(&s, Payment::from_pool()).is_err());
}

/// Rules 702.137a / 118.9 / 601.2f-h: once an opponent lost life this
/// turn, the spell is cast for {R}; "if its spectacle cost was paid" holds.
#[test]
fn rule_702_137a_spectacle_cost_pays_for_the_spell() {
    let s = position(Some((1, 0)));
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&cast_skewer(&s, spectacle()).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 25, "its spectacle cost was paid");
}

/// Rule 702.137a (Skewer the Critics's ruling): only the loss matters, not
/// the life total: an opponent who lost 1 then gained 2 still lost life.
#[test]
fn rule_702_137a_spectacle_counts_life_lost_even_if_regained() {
    let s = position(Some((1, 2)));
    assert_eq!(s.player(P1).life, 21);
    assert!(cast_skewer(&s, spectacle()).is_ok());
}

/// Rule 702.137a (ruling): spectacle doesn't change when the spell may be
/// cast: a sorcery still can't be cast on the opponent's turn.
#[test]
fn rule_702_137a_spectacle_keeps_the_timing() {
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, skewer())
        .card_in_hand(P0, bleed(1, 0))
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand_named(P0, "Test Bleed").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    assert!(cast_skewer(&s, spectacle()).is_err());
}
