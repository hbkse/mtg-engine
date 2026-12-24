use crate::helpers::*;
use crate::ids::DUSK_ROSE_RELIQUARY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dusk Rose Reliquary: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Ward {2} (Whenever this artifact becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this artifact enters, exile target artifact or creature an opponent controls until this artifact leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DUSK_ROSE_RELIQUARY, "Dusk Rose Reliquary", "{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this artifact enters, exile target artifact or creature an opponent controls until this artifact leaves the battlefield."),
        )
}
