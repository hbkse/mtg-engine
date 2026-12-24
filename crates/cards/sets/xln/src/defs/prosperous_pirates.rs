use crate::helpers::*;
use crate::ids::PROSPEROUS_PIRATES;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Prosperous Pirates: When this creature enters, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPEROUS_PIRATES,
        "Prosperous Pirates",
        "{4}{U}",
        &["Human", "Pirate"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("xln", token_ids::TREASURE), 2))
            .with_text("When this creature enters, create two Treasure tokens."),
    )
}
