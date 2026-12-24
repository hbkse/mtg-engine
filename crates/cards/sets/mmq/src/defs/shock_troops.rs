use crate::ids::SHOCK_TROOPS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shock Troops: Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOCK_TROOPS,
        "Shock Troops",
        "{3}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Sacrifice this creature: It deals 2 damage to any target."),
    )
}
