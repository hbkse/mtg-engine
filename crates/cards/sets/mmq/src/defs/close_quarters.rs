use crate::helpers::*;
use crate::ids::CLOSE_QUARTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Close Quarters: Whenever a creature you control becomes blocked, this enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CLOSE_QUARTERS, "Close Quarters", "{2}{R}{R}").with_ability(
        Ability::triggered(
            // Rule 509.3c: once per blocked creature.
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever a creature you control becomes blocked, this enchantment deals 1 damage to any target."),
    )
}
