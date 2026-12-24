use crate::helpers::*;
use crate::ids::PLUNDERING_PIRATE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Plundering Pirate: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLUNDERING_PIRATE,
        "Plundering Pirate",
        "{2}{R}",
        &["Orc", "Pirate"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("lci", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
