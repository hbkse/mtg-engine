use crate::ids::JHOIRAS_TIMEBUG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Jhoira's Timebug: {T}: Choose target permanent you control or suspended card you own. If that permanent or card has a time counter on it, you may remove a time counter from it or put another time counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRAS_TIMEBUG,
        "Jhoira's Timebug",
        "{2}",
        &["Insect"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::permanent().you_control(),
                    ObjectFilter::suspended().you_own(),
                ]),
            )],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Counters(CounterKind::time()),
                    },
                    n: 1,
                },
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::RemoveCounters {
                            from: Objects::Target(0),
                            counter: CounterKind::time(),
                            count: Amount::Fixed(1),
                        },
                        Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::time(),
                            count: Amount::Fixed(1),
                        },
                    ])),
                },
            ),
        )
        .with_text("{T}: Choose target permanent you control or suspended card you own. If that permanent or card has a time counter on it, you may remove a time counter from it or put another time counter on it."),
    )
}
