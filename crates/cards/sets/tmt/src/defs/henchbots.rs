use crate::ids::HENCHBOTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Henchbots: When this creature enters, exile target tapped creature an opponent controls until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HENCHBOTS, "Henchbots", "{4}", &["Robot"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls().tapped(true),
                )],
                // Rule 610.3.
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this creature enters, exile target tapped creature an opponent controls until this creature leaves the battlefield."),
        )
}
