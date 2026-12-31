use crate::helpers::*;
use crate::ids::AUNT_MAY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aunt May: Whenever another creature you control enters, you gain 1 life. If it's a Spider, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUNT_MAY, "Aunt May", "{W}", &["Human", "Citizen"], 0, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control().other()),
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::permanent().subtype("Spider"),
                        },
                        plus_one_counter(Objects::Triggering),
                    ),
                ]),
            )
            .with_text("Whenever another creature you control enters, you gain 1 life. If it's a Spider, put a +1/+1 counter on it."),
        )
}
