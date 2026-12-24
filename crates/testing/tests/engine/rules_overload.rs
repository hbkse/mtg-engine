//! Overload (rule 702.96): "You may choose to pay [cost] rather than pay
//! this spell's mana cost" and "If you chose to pay this spell's overload
//! cost, change its text by replacing all instances of the word 'target'
//! with the word 'each.'"

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Blast" {R}: deals 2 damage to target creature you don't control.
/// Overload {3}{R}: to each creature you don't control.
fn blast() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", "{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::damage(2, 0),
        )
        .with_overload(
            "{3}{R}",
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                amount: Amount::Fixed(2),
            },
        )
}

fn overload() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

fn hexproof_bear() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-shy-bear"),
        "Shy Bear",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Hexproof])
}

/// Rule 702.96a: cast for its mana cost, it targets one creature.
#[test]
fn rule_702_96a_cast_normally_it_targets() {
    let s = Scenario::new()
        .card_in_hand(P0, blast())
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blast").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some());
}

/// Rules 702.96a-c: overloaded, it has no targets and affects each
/// creature you don't control, a hexproof one included (702.96b); its mana
/// value stays the printed one's.
#[test]
fn rule_702_96b_overloaded_it_affects_each_without_targeting() {
    let s = Scenario::new()
        .card_in_hand(P0, blast())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .permanent(P1, hexproof_bear())
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blast").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "{{R}} alone needs a target"
    );
    let s = cast_from(&s, P0, card, vec![], overload()).unwrap();
    let spell = s.stack.last().unwrap().source_object();
    assert_eq!(
        s.characteristics(spell).unwrap().mana_value(),
        1,
        "the mana value is unchanged"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield_named(P1, "Shy Bear").is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}}{{R}} paid");
}

/// Rule 702.96a: a card without overload can't be cast for one.
#[test]
fn rule_702_96a_no_overload_without_the_keyword() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    assert!(cast_from(&s, P0, card, vec![], overload()).is_err());
}

/// Rule 702.96a: the query offers the overloaded cast.
#[test]
fn rule_702_96a_overload_action_is_offered() {
    let s = Scenario::new()
        .card_in_hand(P0, blast())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blast").unwrap();
    let action = queries::overload_action(&s, card).expect("castable overloaded");
    let s = resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
