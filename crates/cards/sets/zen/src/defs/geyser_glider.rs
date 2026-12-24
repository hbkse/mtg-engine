use crate::helpers::*;
use crate::ids::GEYSER_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Geyser Glider: Landfall — Whenever a land you control enters, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEYSER_GLIDER,
        "Geyser Glider",
        "{3}{R}{R}",
        &["Elemental", "Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains flying until end of turn."),
    )
}
