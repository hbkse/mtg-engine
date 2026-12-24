use crate::helpers::*;
use crate::ids::REDCAP_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Redcap Thief: When this creature enters, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDCAP_THIEF,
        "Redcap Thief",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
