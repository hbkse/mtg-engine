use crate::helpers::*;
use crate::ids::UMBRAL_COLLAR_ZEALOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Umbral Collar Zealot: Sacrifice another creature or artifact: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMBRAL_COLLAR_ZEALOT,
        "Umbral Collar Zealot",
        "{1}{B}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                artifact_or_creature().you_control().other(),
            )],
            vec![],
            Effect::surveil(1),
        )
        .with_text("Sacrifice another creature or artifact: Surveil 1."),
    )
}
