use crate::helpers::*;
use crate::ids::SPITEFUL_BULLY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spiteful Bully: At the beginning of your upkeep, this creature deals 3 damage to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPITEFUL_BULLY, "Spiteful Bully", "{1}{B}", &["Phyrexian", "Zombie", "Mercenary"], 3, 3)
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::damage(3, 0),
        )
        .with_text("At the beginning of your upkeep, this creature deals 3 damage to target creature you control."),
    )
}
