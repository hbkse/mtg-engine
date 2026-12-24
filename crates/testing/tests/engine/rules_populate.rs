//! Populate (rule 701.36): choose a creature token you control and create a
//! token that's a copy of it.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn bear_token() -> CardDefinition {
    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
}

fn sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{G}")
        .spell(vec![], effect)
}

/// Rules 701.36a: the creature token chosen is copied; a nontoken creature
/// can't be chosen. A token created by the same spell may be the one.
#[test]
fn rule_701_36a_populate_copies_a_creature_token_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            sorcery(
                "Grow",
                Effect::seq(vec![
                    Effect::create_tokens(bear_token(), 1),
                    Effect::populate(),
                ]),
            ),
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Grow").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let tokens = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .count()
    };
    // With one creature token, it's the one chosen (no choice to make, or
    // a choice among one).
    let s = if s.pending.is_some() {
        let token = s
            .permanents()
            .find(|o| o.card.is_token)
            .map(|o| o.id)
            .unwrap();
        choose(&s, P0, vec![token])
    } else {
        s
    };
    assert_eq!(tokens(&s), 2);
}

/// Rule 701.36b: with no creature token, populating creates nothing.
#[test]
fn rule_701_36b_populate_with_no_creature_token_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, sorcery("Grow", Effect::populate()))
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Grow").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

/// Rules 701.36a / 508.4: "populate. The token enters tapped and attacking":
/// the copy enters attacking (as one event), whatever its own abilities say
/// about attacking; a token that isn't a creature when copied enters tapped
/// but not attacking.
#[test]
fn rule_701_36a_populating_tapped_and_attacking() {
    let relic = CardDefinition {
        is_token: true,
        ..CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "")
    };
    let run = |token: CardDefinition, animate: bool| {
        let name = token.name.clone();
        let mut effects = vec![];
        if animate {
            effects.push(Effect::Continuous {
                what: Objects::Matching(ObjectFilter::permanent().token(true)),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            });
        }
        effects.push(Effect::populate_tapped_and_attacking());
        let charge = CardDefinition::instant(OracleId::new("test-charge"), "Charge", "{0}")
            .spell(vec![], Effect::seq(effects));
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, token)
            .card_in_hand(P0, charge)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let first = s.permanents().find(|o| o.card.is_token).unwrap().id;
        let s = attack(&s, P0, &[bears], P1);
        let card = s.find_in_hand_named(P0, "Charge").unwrap();
        let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        if s.pending.is_some() {
            s = choose(&s, P0, vec![first]);
        }
        let copy = s
            .permanents()
            .find(|o| o.card.name == name && o.id != first)
            .unwrap();
        (copy.tapped, copy.attacking)
    };
    let wall = bear_token().with_keywords(&[Keyword::Defender]);
    assert_eq!(run(wall, false), (true, Some(AttackTarget::Player(P1))));
    assert_eq!(run(relic, true), (true, None));
}
