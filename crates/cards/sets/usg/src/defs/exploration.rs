use crate::ids::EXPLORATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Exploration: You may play an additional land on each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXPLORATION, "Exploration", "{G}")
        .with_ability(Ability::Static(StaticAbility::AdditionalLand))
}
