use crate::helpers::*;
use crate::ids::PITILESS_PLUNDERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pitiless Plunderer: Whenever another creature you control dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITILESS_PLUNDERER,
        "Pitiless Plunderer",
        "{3}{B}",
        &["Human", "Pirate"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::create_tokens(token("rix", token_ids::TREASURE), 1),
        )
        .with_text("Whenever another creature you control dies, create a Treasure token."),
    )
}
