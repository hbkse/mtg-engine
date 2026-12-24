use crate::helpers::*;
use crate::ids::GOBLIN_INSTIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Instigator: When this creature enters, create a 1/1 red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_INSTIGATOR,
        "Goblin Instigator",
        "{1}{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m19", token_ids::GOBLIN_1_1_RED),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 red Goblin creature token."),
    )
}
