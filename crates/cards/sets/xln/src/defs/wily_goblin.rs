use crate::helpers::*;
use crate::ids::WILY_GOBLIN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wily Goblin: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILY_GOBLIN,
        "Wily Goblin",
        "{R}{R}",
        &["Goblin", "Pirate"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("xln", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
