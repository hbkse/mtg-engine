use crate::helpers::*;
use crate::ids::VISCERA_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viscera Seer: Sacrifice a creature: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISCERA_SEER,
        "Viscera Seer",
        "{B}",
        &["Vampire", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::scry(1),
        )
        .with_text("Sacrifice a creature: Scry 1."),
    )
}
