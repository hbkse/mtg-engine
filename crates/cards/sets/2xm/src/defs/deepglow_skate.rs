use crate::ids::DEEPGLOW_SKATE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deepglow Skate: When this creature enters, double the number of each kind of counter on any number of target permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEEPGLOW_SKATE, "Deepglow Skate", "{4}{U}", &["Fish"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::permanent().any_number()],
                Effect::DoubleCounters {
                    on: Objects::EachTarget,
                    counter: None,
                },
            )
            .with_text(
                "When this creature enters, double the number of each kind of counter on any number of target permanents.",
            ),
        )
}
