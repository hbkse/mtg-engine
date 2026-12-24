//! Squad (rules 702.157a-b).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn recruit() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-recruit"),
        "Recruit",
        "{1}",
        &["Soldier"],
        2,
        2,
    )
}

fn squad_paid(times: &[u32]) -> Payment {
    Payment {
        additional: times
            .iter()
            .enumerate()
            .map(|(instance, times)| AdditionalCost::Repeatable {
                instance,
                times: *times,
            })
            .collect(),
        ..Payment::default()
    }
}

fn recruits(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.card.name == "Recruit" && o.controller == P0)
        .count()
}

/// Rule 702.157a: each time the squad cost was paid makes a token copy as the
/// creature enters; the tokens' own wasn't paid. Unpaid, nothing triggers.
#[test]
fn squad_makes_a_token_copy_for_each_time_it_was_paid() {
    let s = Scenario::new()
        .card_in_hand(P0, recruit().squad("{2}"))
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let g = resolve_top(&cast_from(&s, P0, card, vec![], squad_paid(&[2])).unwrap());
    assert_eq!(g.player(P0).mana_pool.total(), 0, "{{1}} and twice {{2}}");
    assert_eq!(g.stack.len(), 1, "one ability");
    let g = resolve_top(&g);
    assert_eq!(recruits(&g), 3);
    assert!(g.stack.is_empty(), "not paid for the tokens");
    assert!(cast_from(&s, P0, card, vec![], squad_paid(&[3])).is_err());
    let g = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(g.stack.is_empty());
    assert_eq!(recruits(&g), 1);
    // What the client offers.
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.repeatable, vec!["{2}"]);
    assert!(info.repeatable_costs.is_empty());
    assert!(info.labels.repeatable[0].starts_with("Squad {2}"));
}

/// Rule 702.157b: each instance counts its own payments.
#[test]
fn each_squad_ability_counts_its_own_payments() {
    let s = Scenario::new()
        .card_in_hand(P0, recruit().squad("{1}").squad("{2}"))
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let g = resolve_top(&cast_from(&s, P0, card, vec![], squad_paid(&[1, 2])).unwrap());
    assert_eq!(g.stack.len(), 2);
    assert_eq!(recruits(&resolve_top(&g)), 1 + 2);
    let g = resolve_top(&resolve_top(&g));
    assert_eq!(recruits(&g), 1 + 1 + 2);
    let g = resolve_top(&cast_from(&s, P0, card, vec![], squad_paid(&[0, 1])).unwrap());
    assert_eq!(g.stack.len(), 1, "the first wasn't paid");
}

/// Rules 702.157a / 601.2f-h: a squad cost that isn't only mana is paid in
/// full each time, with other cards.
#[test]
fn squad_costs_other_than_mana_are_paid_each_time() {
    let costs = vec![
        Cost::Mana(ManaCost::parse("{1}").unwrap()),
        Cost::DiscardCard,
    ];
    let s = Scenario::new()
        .card_in_hand(P0, recruit().squad_with(costs, "{1}, Discard a card"))
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let pay = |discards: &[ObjectId]| {
        let mut p = squad_paid(&[2]);
        p.additional
            .extend(discards.iter().map(|d| AdditionalCost::Discard(*d)));
        p
    };
    assert!(cast_from(&s, P0, card, vec![], pay(&[forest])).is_err());
    assert!(cast_from(&s, P0, card, vec![], pay(&[forest, forest])).is_err());
    let g = cast_from(&s, P0, card, vec![], pay(&[forest, bolt])).unwrap();
    assert!(g.player(P0).hand.is_empty());
    let g = resolve_top(&resolve_top(&g));
    assert_eq!(recruits(&g), 3);
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.repeatable_costs.len(), 1);
    assert_eq!(info.repeatable_costs[0].len(), 1, "the discard");
}

/// Rules 702.157a / 707.10: a copy of the spell paid what the spell did.
#[test]
fn a_copy_of_the_spell_has_its_squad_payments() {
    let copy = CardDefinition::instant(OracleId::new("test-copy"), "Copy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, recruit().squad("{2}"))
        .card_in_hand(P0, copy)
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let s = cast_from(&s, P0, card, vec![], squad_paid(&[1])).unwrap();
    let spell = s.stack.last().unwrap().source_object();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-copy"),
        vec![Target::Object(spell)],
        Payment::default(),
    );
    let mut s = resolve_top(&s);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(recruits(&s), 4);
}

/// Rules 702.157a / 118.3: "Squad—Exile two cards from your graveyard" paid
/// twice takes two different cards each time, no more and no fewer.
#[test]
fn a_squad_cost_of_several_cards_takes_them_each_time() {
    let two = Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2);
    let s = Scenario::new()
        .card_in_hand(
            P0,
            recruit().squad_with(vec![two], "Exile two cards from your graveyard"),
        )
        .graveyard(P0, &[FOREST; 5])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let yard = s.player(P0).graveyard.to_vec();
    let pay = |times: u32, cards: usize| {
        let mut p = squad_paid(&[times]);
        p.additional
            .extend(yard[..cards].iter().map(|id| AdditionalCost::Exile(*id)));
        cast_from(&s, P0, card, vec![], p)
    };
    for (times, cards) in [(1, 1), (1, 3), (2, 2), (2, 3), (2, 5)] {
        assert!(pay(times, cards).is_err(), "{times} times with {cards}");
    }
    for times in 0..=2 {
        let g = pay(times, 2 * times as usize).unwrap();
        assert_eq!(g.player(P0).graveyard.len(), 5 - 2 * times as usize);
        let g = resolve_top(&g);
        let g = if times > 0 { resolve_top(&g) } else { g };
        assert_eq!(recruits(&g), 1 + times as usize);
    }
    let sacrifice = Cost::SacrificeAnyNumber {
        filter: ObjectFilter::creature().you_control(),
        min: Amount::Fixed(1),
        together: vec![Together::AtMost(Amount::Fixed(1))],
    };
    let s = Scenario::new()
        .card_in_hand(
            P0,
            recruit().squad_with(vec![sacrifice], "Sacrifice a creature"),
        )
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Recruit").unwrap();
    let mut p = squad_paid(&[2]);
    p.additional
        .extend(s.permanents().map(|o| AdditionalCost::Sacrifice(o.id)));
    assert!(cast_from(&s, P0, card, vec![], p).is_ok());
}
