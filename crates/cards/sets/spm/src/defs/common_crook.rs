use crate::helpers::*;
use crate::ids::COMMON_CROOK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Common Crook: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMON_CROOK,
        "Common Crook",
        "{1}{B}",
        &["Human", "Rogue", "Villain"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("spm", token_ids::TREASURE), 1))
            .with_text("When this creature dies, create a Treasure token."),
    )
}
