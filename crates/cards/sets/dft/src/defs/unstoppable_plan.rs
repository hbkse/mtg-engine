use crate::helpers::*;
use crate::ids::UNSTOPPABLE_PLAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Unstoppable Plan: At the beginning of your end step, untap all nonland permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNSTOPPABLE_PLAN, "Unstoppable Plan", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Untap(Objects::Matching(nonland_permanent().you_control())),
        )
        .with_text("At the beginning of your end step, untap all nonland permanents you control."),
    )
}
