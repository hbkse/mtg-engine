use crate::helpers::*;
use crate::ids::BEETLEBACK_CHIEF;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beetleback Chief: When this creature enters, create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEETLEBACK_CHIEF,
        "Beetleback Chief",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ema", token_ids::GOBLIN_1_1_RED),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 red Goblin creature tokens."),
    )
}
