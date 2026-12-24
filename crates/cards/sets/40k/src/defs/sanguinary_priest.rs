use crate::helpers::*;
use crate::ids::SANGUINARY_PRIEST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sanguinary Priest: Lifelink
// Blood Chalice — Whenever another creature you control dies, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINARY_PRIEST,
        "Sanguinary Priest",
        "{3}{B}",
        &["Astartes", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Blood Chalice — Whenever another creature you control dies, this creature deals 1 damage to any target."),
    )
}
