use crate::helpers::*;
use crate::ids::KAZANDU_NECTARPOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kazandu Nectarpot: Landfall — Whenever a land you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZANDU_NECTARPOT,
        "Kazandu Nectarpot",
        "{1}{G}",
        &["Insect"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::gain_life(1))
            .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
    )
}
