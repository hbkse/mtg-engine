use crate::helpers::*;
use crate::ids::DIRE_FLEET_HOARDER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dire Fleet Hoarder: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_HOARDER,
        "Dire Fleet Hoarder",
        "{1}{B}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("xln", token_ids::TREASURE), 1))
            .with_text("When this creature dies, create a Treasure token."),
    )
}
