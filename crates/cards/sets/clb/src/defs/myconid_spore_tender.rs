use crate::helpers::*;
use crate::ids::MYCONID_SPORE_TENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Myconid Spore Tender: Infesting Spores — When this creature enters, destroy up to one target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYCONID_SPORE_TENDER, "Myconid Spore Tender", "{3}{G}", &["Fungus"], 4, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_enchantment()).optional()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Infesting Spores — When this creature enters, destroy up to one target artifact or enchantment."),
        )
}
