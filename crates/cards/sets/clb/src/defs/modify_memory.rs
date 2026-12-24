use crate::helpers::*;
use crate::ids::MODIFY_MEMORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Modify Memory: Exchange control of two target creatures controlled by different players. If you control neither creature, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MODIFY_MEMORY, "Modify Memory", "{4}{U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_controller_from(0),
        ],
        Effect::seq(vec![
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
            // Checked after the exchange (608.2c). Rule 608.2b: who controls
            // an illegal target isn't known, and nothing is drawn then.
            Effect::when(
                Condition::All(vec![
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::creature().among_targets()),
                        n: 2,
                    },
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::creature().among_targets().you_control()),
                        n: 0,
                    },
                ]),
                Effect::draw(3),
            ),
        ]),
    )
}
