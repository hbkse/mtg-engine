use crate::helpers::*;
use crate::ids::INVASIVE_MANEUVERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasive Maneuvers: Invasive Maneuvers deals 3 damage to target creature. It deals 5 damage instead if you control a Spacecraft.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVASIVE_MANEUVERS, "Invasive Maneuvers", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            you_control_one(
                ObjectFilter::permanent()
                    .subtype("Spacecraft")
                    .you_control(),
            ),
            Effect::damage(5, 0),
            Effect::damage(3, 0),
        ),
    )
}
