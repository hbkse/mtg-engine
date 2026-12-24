use crate::helpers::*;
use crate::ids::GOBLIN_BOMBARDMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Bombardment: Sacrifice a creature: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_BOMBARDMENT, "Goblin Bombardment", "{1}{R}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Sacrifice a creature: This enchantment deals 1 damage to any target."),
    )
}
