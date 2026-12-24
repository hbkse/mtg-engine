use crate::helpers::*;
use crate::ids::RECKLESS_ASSAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reckless Assault: {1}, Pay 2 life: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RECKLESS_ASSAULT, "Reckless Assault", "{2}{B}{R}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::PayLife(2)],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, Pay 2 life: This enchantment deals 1 damage to any target."),
    )
}
