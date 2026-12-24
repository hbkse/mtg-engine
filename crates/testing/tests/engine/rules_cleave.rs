//! Cleave (rule 702.148): "You may cast this spell by paying [cost] rather
//! than paying its mana cost" and "If this spell's cleave cost was paid,
//! change its text by removing all text found within square brackets"
//! (a text-changing effect, 702.148b, 612): the card carries its cleaved
//! version, which the spell has while it's cast for its cleave cost.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Retribution" {1}{W} instant, cleave {3}{W}: "Destroy target
/// [attacking] creature."
fn retribution() -> CardDefinition {
    CardDefinition::instant(
        OracleId::new("test-retribution"),
        "Test Retribution",
        "{1}{W}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_cleave(
        "{3}{W}",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Test Flare" {1}{R} instant, cleave {X}{R}: "Test Flare deals [1]
/// damage to any target" — cleaved, X damage.
fn flare() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-flare"), "Test Flare", "{1}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_cleave(
            "{X}{R}",
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
}

fn cleave() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Cleave),
        ..Payment::from_pool()
    }
}

/// Rules 702.148 / 702.148a: cast for its mana cost, a cleave spell's text
/// in square brackets applies ("attacking creature").
#[test]
fn cast_normally_the_bracketed_words_apply() {
    let s = Scenario::new()
        .card_in_hand(P0, retribution())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Retribution").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
}

/// Rules 702.148a-b: cast for its cleave cost (an alternative cost), the
/// bracketed words are removed by a text-changing effect (612) while it's on
/// the stack; in the graveyard it's the printed card again.
#[test]
fn cast_for_its_cleave_cost_the_bracketed_words_are_gone() {
    let s = Scenario::new()
        .card_in_hand(P0, retribution())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Retribution").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(giant)], cleave()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{3}}{{W}}");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // In the graveyard it's the printed card again.
    let back = s.find_in_graveyard_named(P0, "Test Retribution").unwrap();
    assert!(
        s.object(back)
            .unwrap()
            .card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Cleave { .. }))
    );
}

#[test]
fn an_x_in_the_cleave_cost_is_announced() {
    let s = Scenario::new()
        .card_in_hand(P0, flare())
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Flare").unwrap();
    assert!(queries::cast_info(&s, card, false).unwrap().has_x);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(3)
            .payment(cleave())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn the_playable_query_offers_the_cleave_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, retribution())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Retribution").unwrap();
    let playable = queries::playable_cards(&s, P0);
    let offers: Vec<&str> = playable
        .cards
        .iter()
        .filter(|c| c.object == card)
        .map(|c| c.label.as_str())
        .collect();
    // No attacking creature: only the cleaved version has a target.
    assert_eq!(offers, vec!["Cast Test Retribution (cleave)"]);
    let offer = playable.cards.iter().find(|c| c.object == card).unwrap();
    apply(&s, offer.action.clone(), &ApplyFlags::NONE).unwrap();
    // The target query judges the cleaved version.
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::spell(card).cleaved(true)).unwrap();
    assert!(!options[0].legal.is_empty(), "{options:?}");
}

/// Rules 702.148a / 118.9: castable only for its cleave cost (no attacking
/// creature to target uncleaved), it can be cast: `can_cast` says so, and
/// the cast it gives is accepted.
#[test]
fn rule_702_148a_can_cast_counts_the_cleave_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, retribution())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Retribution").unwrap();
    let found = queries::cast_action(&s, card, false, None).expect("can_cast finds a cast");
    apply(&s, found, &ApplyFlags::NONE).expect("which apply accepts");
}
