use crate::helpers::*;
use crate::ids::SAILOR_OF_MEANS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sailor of Means: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAILOR_OF_MEANS,
        "Sailor of Means",
        "{2}{U}",
        &["Human", "Pirate"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("xln", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
