use crate::ids::GHIRAPUR_AETHER_GRID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghirapur Aether Grid: Tap two untapped artifacts you control: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GHIRAPUR_AETHER_GRID, "Ghirapur Aether Grid", "{2}{R}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(), 2)],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Tap two untapped artifacts you control: This enchantment deals 1 damage to any target."),
    )
}
