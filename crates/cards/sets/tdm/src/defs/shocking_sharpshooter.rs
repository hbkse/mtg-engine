use crate::helpers::*;
use crate::ids::SHOCKING_SHARPSHOOTER;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shocking Sharpshooter: Reach
// Whenever another creature you control enters, this creature deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOCKING_SHARPSHOOTER,
        "Shocking Sharpshooter",
        "{1}{R}",
        &["Human", "Archer"],
        1,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever another creature you control enters, this creature deals 1 damage to target opponent."),
    )
}
