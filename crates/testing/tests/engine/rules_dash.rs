//! Dash (rule 702.109): an alternative cost (118.9) whose permanent has
//! haste and returns to its owner's hand at the beginning of the next end
//! step (608.3g: the delayed trigger is created as it enters).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn pay(sources: &[ObjectId], alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::tap(sources)
    }
}

/// A 3/3 for {3}{R} with "Dash {1}{R}".
fn test_dasher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dasher"),
        "Test Dasher",
        "{3}{R}",
        &["Warrior"],
        3,
        3,
    )
    .dash("{1}{R}")
}

/// Rules 702.109a, 608.3g: cast for its dash cost, the permanent has haste
/// and returns to its owner's hand at the beginning of the next end step.
#[test]
fn rule_702_109a_a_dashed_creature_has_haste_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .card_in_hand(P0, test_dasher())
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Dasher").unwrap();
    // Two Mountains pay the dash cost, not the mana cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&mountains[..2])).is_err());
    let info = queries::cast_info(&s, card, false).unwrap();
    let dash = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Dash)
        .unwrap_or_else(|| panic!("dash offered: {:?}", info.keyword_costs));
    assert!(!dash.required);
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&mountains[..2], AlternativeCost::Dash),
    )
    .unwrap();
    let spell = spell_at(&cast, 0);
    // Rule 118.9c: its mana value is still its mana cost's.
    assert_eq!(cast.object(spell).unwrap().card.mana_value(), 4);
    assert!(cast.delayed_triggers.is_empty(), "rule 608.3g: not yet");
    let mut g = Game {
        s: resolve_top(&cast),
    };
    let dasher = g.s.find_on_battlefield_named(P0, "Test Dasher").unwrap();
    assert_eq!(g.s.delayed_triggers.len(), 1, "created as it entered");
    assert!(g.s.has_keyword(dasher, Keyword::Haste));
    g.advance_to(1, Step::End);
    g.resolve_top();
    assert!(g.s.find_on_battlefield_named(P0, "Test Dasher").is_none());
    assert!(g.s.find_in_hand_named(P0, "Test Dasher").is_some());
}

/// Rule 702.109a: cast for its mana cost, none of it applies.
#[test]
fn rule_702_109a_a_creature_cast_normally_isnt_dashed() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .card_in_hand(P0, test_dasher())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Dasher").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&mountains)).unwrap());
    let dasher = s.find_on_battlefield_named(P0, "Test Dasher").unwrap();
    assert!(!s.has_keyword(dasher, Keyword::Haste));
    assert!(s.delayed_triggers.is_empty());
}

/// Rules 118.7a, 601.2b, 601.2f: "dash costs you pay cost {2} less" is a
/// cost reduction for spells cast for their dash cost: the alternative cost
/// is announced before the total cost is determined. Cast normally, the
/// spell costs full price.
#[test]
fn rule_601_2f_dash_costs_cost_less() {
    let reducer = CardDefinition::creature(
        OracleId::new("test-dash-reducer"),
        "Test Reducer",
        "{2}{R}",
        &["Orc"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with(Predicate::AlternativeCostPaid(AlternativeCost::Dash)),
        amount: 2,
        per: None,
    }));
    let s = Scenario::new()
        .permanent(P0, reducer)
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_dasher())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Dasher").unwrap();
    // {1}{R} less {2}: {R}.
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&mountains[..1], AlternativeCost::Dash),
    );
    assert!(cast.is_ok(), "{:?}", cast.err());
    // {3}{R} less nothing: two Mountains aren't enough.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&mountains)).is_err());
}

/// Rules 118.9 / 601.2b / 601.2f: "dash costs your opponents pay cost {2}
/// more" ("flashback costs your opponents pay cost {2} more"): an increase
/// sees the announced alternative cost as a reduction does.
#[test]
fn rule_601_2f_dash_costs_cost_more() {
    let tax = CardDefinition::artifact(OracleId::new("test-dash-tax"), "Test Tax", "{2}")
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell()
                .with(Predicate::AlternativeCostPaid(AlternativeCost::Dash))
                .opponent_controls(),
            amount: 2,
        }));
    let s = Scenario::new()
        .permanent(P1, tax)
        .battlefield(P0, &[MOUNTAIN; 4])
        .card_in_hand(P0, test_dasher())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Dasher").unwrap();
    let dash = |n: usize| {
        let paid = pay(&mountains[..n], AlternativeCost::Dash);
        cast_from(&s, P0, card, vec![], paid)
    };
    assert!(dash(2).is_err(), "{{1}}{{R}} and {{2}} more");
    assert!(dash(4).is_ok(), "{:?}", dash(4).err());
    // Cast normally it costs its {3}{R}.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&mountains)).is_ok());
}

/// Rule 702.109a: a card without dash can't be cast for a dash cost.
#[test]
fn rule_702_109a_a_card_without_dash_cant_use_it() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &BEAR_CUB,
            vec![],
            pay(&forests, AlternativeCost::Dash)
        )
        .is_err()
    );
}
