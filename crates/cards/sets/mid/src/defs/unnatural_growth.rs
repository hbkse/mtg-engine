use crate::helpers::*;
use crate::ids::UNNATURAL_GROWTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Unnatural Growth: At the beginning of each combat, double the power and toughness of each creature you control until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNNATURAL_GROWTH, "Unnatural Growth", "{1}{G}{G}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::double_power_toughness(Objects::Matching(creatures_you_control())),
        )
        .with_text("At the beginning of each combat, double the power and toughness of each creature you control until end of turn."),
    )
}
