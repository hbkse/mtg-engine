use crate::helpers::*;
use crate::ids::BRAZEN_FREEBOOTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brazen Freebooter: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_FREEBOOTER,
        "Brazen Freebooter",
        "{3}{R}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("rix", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
