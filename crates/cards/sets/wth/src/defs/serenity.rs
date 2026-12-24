use crate::helpers::*;
use crate::ids::SERENITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Serenity: At the beginning of your upkeep, destroy all artifacts and enchantments. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SERENITY, "Serenity", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(artifact_or_enchantment())),
        )
        .with_text("At the beginning of your upkeep, destroy all artifacts and enchantments. They can't be regenerated."),
    )
}
