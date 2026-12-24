use crate::helpers::*;
use crate::ids::GOBLIN_GANG_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Gang Leader: When this creature enters, create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GANG_LEADER,
        "Goblin Gang Leader",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mb2", token_ids::GOBLIN_1_1_RED),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 red Goblin creature tokens."),
    )
}
