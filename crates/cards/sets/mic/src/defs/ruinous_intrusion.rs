use crate::helpers::*;
use crate::ids::RUINOUS_INTRUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ruinous Intrusion: Exile target artifact or enchantment. Put X +1/+1 counters on target creature you control, where X is the mana value of the permanent exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUINOUS_INTRUSION, "Ruinous Intrusion", "{3}{G}").spell(
        vec![
            TargetSpec::object(artifact_or_enchantment()),
            // Rule 115.3: a second "target", which may be the same permanent.
            TargetSpec::creature().you_control().separate_word(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("exiled"),
                    n: 1,
                },
                // Rule 608.2h: the permanent as it last existed on the battlefield.
                Effect::PutCounters {
                    on: Objects::Target(1),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ),
        ]),
    )
}
