//! Buyback (rule 702.27): an optional additional cost; paid, the spell
//! goes to its owner's hand as it resolves.

use crate::common::*;
use mtg_engine::*;

/// "Buyback {2}. Draw a card." for {U}.
fn study() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-study"), "Study", "{U}")
        .with_ability(Ability::buyback("{2}"))
        .spell(vec![], Effect::draw(1))
}

/// "Buyback—Discard two cards. Draw a card." for {U}.
fn recall() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-recall"), "Recall", "{U}")
        .with_ability(Ability::buyback_with(vec![Cost::discard_cards(
            ObjectFilter::card_in_hand(),
            2,
            vec![],
        )]))
        .spell(vec![], Effect::draw(1))
}

fn bought_back() -> Payment {
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    p
}

fn in_hand(s: &GameState, name: &str) -> bool {
    s.find_in_hand_named(P0, name).is_some()
}

fn in_graveyard(s: &GameState, name: &str) -> bool {
    s.player(P0)
        .graveyard
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

/// Rule 702.27a: paid, the card returns to its owner's hand as it
/// resolves; its mana is added to the cost (601.2f).
#[test]
fn rule_702_27a_paid_buyback_returns_the_card_to_hand() {
    let s = Scenario::new()
        .card_in_hand(P0, study())
        .library(P0, &[])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = s.find_in_hand_named(P0, "Study").unwrap();
    let s = cast_from(&s, P0, id, vec![], bought_back()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(in_hand(&s, "Study"));
    assert!(!in_graveyard(&s, "Study"));
    let info =
        mtg_engine::queries::cast_info(&s, s.find_in_hand_named(P0, "Study").unwrap(), false)
            .unwrap();
    assert_eq!(info.buyback.as_deref(), Some("{2}"));
}

/// Rule 702.27a: unpaid, it goes to the graveyard; the cost can't be
/// declared without the mana for it.
#[test]
fn rule_702_27a_unpaid_buyback_goes_to_the_graveyard() {
    let s = Scenario::new()
        .card_in_hand(P0, study())
        .mana(P0, ManaType::Blue, 2)
        .build();
    let id = s.find_in_hand_named(P0, "Study").unwrap();
    assert!(cast_from(&s, P0, id, vec![], bought_back()).is_err());
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    assert!(in_graveyard(&s, "Study"));
}

/// Rule 702.27a ("as it resolves"): a countered spell with buyback paid
/// goes to the graveyard.
#[test]
fn rule_702_27a_countered_spell_goes_to_the_graveyard() {
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Negate", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .card_in_hand(P0, study())
        .card_in_hand(P0, counter)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = s.find_in_hand_named(P0, "Study").unwrap();
    let s = cast_from(&s, P0, id, vec![], bought_back()).unwrap();
    let spell = s.stack[0].source_object();
    let negate = s.find_in_hand_named(P0, "Negate").unwrap();
    let s = cast_from(
        &s,
        P0,
        negate,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, "Study"));
}

/// Rule 702.27a: a buyback cost that isn't mana ("Discard two cards") is
/// paid with the spell's other costs, the cards named in the payment.
#[test]
fn rule_702_27a_buyback_cost_other_than_mana() {
    let s = Scenario::new()
        .card_in_hand(P0, recall())
        .card_in_hand(P0, study())
        .card_in_hand(P0, study())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s.find_in_hand_named(P0, "Recall").unwrap();
    let discards: Vec<_> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|c| *c != id)
        .collect();
    assert!(
        cast_from(&s, P0, id, vec![], bought_back()).is_err(),
        "the cards to discard must be named"
    );
    let mut p = bought_back();
    p.additional
        .extend(discards.iter().map(|c| AdditionalCost::Discard(*c)));
    let s = resolve_top(&cast_from(&s, P0, id, vec![], p).unwrap());
    assert!(in_hand(&s, "Recall"));
    assert!(!in_hand(&s, "Study"), "both discarded");
}

/// Rules 702.27a / 118.7a: "buyback costs cost {2} less": each player's
/// buyback costs, their generic mana only, never below {0} and never the
/// rest of what the spell costs.
#[test]
fn rule_118_7a_buyback_costs_that_cost_less() {
    let crystal = |amount| {
        CardDefinition::artifact(OracleId::new("test-crystal"), "Crystal", "{3}").with_ability(
            Ability::Static(StaticAbility::BuybackCostReduction { amount }),
        )
    };
    let dear = CardDefinition::sorcery(OracleId::new("test-dear"), "Dear", "{2}")
        .with_ability(Ability::buyback("{1}{U}"))
        .spell(vec![], Effect::draw(1));
    let s = |blue| {
        Scenario::new()
            .permanent(P1, crystal(2))
            .card_in_hand(P0, study())
            .card_in_hand(P0, dear.clone())
            .library(P0, &[])
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let cast = |s: &GameState, name: &str| {
        let id = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, id, vec![], bought_back())
    };
    let bought = resolve_top(&cast(&s(1), "Study").unwrap());
    assert!(in_hand(&bought, "Study"));
    assert!(cast(&s(2), "Dear").is_err(), "the spell itself costs {{2}}");
    let bought = resolve_top(&cast(&s(3), "Dear").unwrap());
    assert!(in_hand(&bought, "Dear"));
    let shown = |name: &str| {
        let s = s(1);
        let id = s.find_in_hand_named(P0, name).unwrap();
        mtg_engine::queries::cast_info(&s, id, false)
            .unwrap()
            .buyback
            .unwrap()
    };
    assert_eq!(shown("Study"), "{0}");
    assert_eq!(shown("Dear"), "{U}");
}
