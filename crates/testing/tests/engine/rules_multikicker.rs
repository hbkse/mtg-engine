//! Multikicker (rules 702.33c-d): a kicker cost that may be paid any
//! number of times; "for each time it was kicked".

use crate::common::*;
use mtg_engine::*;

/// A {0} 1/1 with multikicker {1} that "enters with a +1/+1 counter on it
/// for each time it was kicked".
fn hawk() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-hawk"), "Hawk", "{0}", &["Bird"], 1, 1)
        .with_ability(Ability::multikicker("{1}"))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::TimesKicked,
            },
            condition: None,
        }))
}

fn cast_kicked(times: u32, mana: u32) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .card_in_hand(P0, hawk())
        .mana(P0, ManaType::Colorless, mana)
        .build();
    let id = s.find_in_hand_named(P0, "Hawk").unwrap();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times }];
    cast_from(&s, P0, id, vec![], p)
}

/// Rules 702.33c-d: kicked three times, it pays the cost three times and
/// counts three; kicked zero times, it's not kicked.
#[test]
fn rule_702_33c_multikicker_paid_any_number_of_times() {
    for times in [0, 1, 3] {
        let s = resolve_stack(&cast_kicked(times, 3).unwrap());
        let hawk = s.find_on_battlefield_named(P0, "Hawk").unwrap();
        assert_eq!(s.power(hawk), Some(1 + times as i32), "kicked {times}");
        assert_eq!(s.player(P0).mana_pool.total(), 3 - times);
    }
}

/// Rule 601.2f: each time adds the cost: four times needs {4}.
#[test]
fn rule_702_33c_each_time_is_paid() {
    assert!(cast_kicked(4, 3).is_err());
}

/// Rule 702.33c: a plain kicker cost can't be paid twice.
#[test]
fn rule_702_33c_plain_kicker_only_once() {
    let card = CardDefinition::creature(OracleId::new("test-k"), "Kicky", "{0}", &["Bird"], 1, 1)
        .with_ability(Ability::kicker("{1}"));
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = s.find_in_hand_named(P0, "Kicky").unwrap();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times: 2 }];
    assert!(cast_from(&s, P0, id, vec![], p).is_err());
}

/// Rules 601.2c / 702.33c: a client asks for the targets with how many times
/// it will be kicked: "another target for each time this spell was kicked".
#[test]
fn rule_601_2c_target_options_count_the_times_kicked() {
    let storm = CardDefinition::instant(OracleId::new("test-storm"), "Storm", "{0}")
        .with_ability(Ability::multikicker("{1}"))
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::creature()
                    .exactly(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    })
                    .different_from_target(0),
            ],
            Effect::Destroy(Objects::EachTarget),
        );
    let s = Scenario::new().card_in_hand(P0, storm).build();
    let id = s.find_in_hand_named(P0, "Storm").unwrap();
    for times in [0, 1, 3] {
        let query = queries::TargetQuery {
            kicked: times > 0,
            times_kicked: times,
            ..queries::TargetQuery::spell(id)
        };
        let options = queries::target_options(&s, P0, &query).unwrap();
        assert_eq!(options[1].max_count, Some(times), "kicked {times}");
    }
}

/// The cast option tells the client it may pay the cost any number of
/// times.
#[test]
fn rule_702_33c_cast_info_marks_multikicker() {
    let s = Scenario::new().card_in_hand(P0, hawk()).build();
    let id = s.find_in_hand_named(P0, "Hawk").unwrap();
    let info = mtg_engine::queries::cast_info(&s, id, false).unwrap();
    assert!(info.multikicker);
    assert_eq!(info.kickers.len(), 1);
}
