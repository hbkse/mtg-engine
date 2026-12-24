use crate::helpers::*;
use crate::ids::JUDITH_THE_SCOURGE_DIVA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Judith, the Scourge Diva: Other creatures you control get +1/+0.
// Whenever a nontoken creature you control dies, Judith deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUDITH_THE_SCOURGE_DIVA,
        "Judith, the Scourge Diva",
        "{1}{B}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 0))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false)),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever a nontoken creature you control dies, Judith deals 1 damage to any target.",
        ),
    )
}
