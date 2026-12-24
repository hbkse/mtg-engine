use crate::helpers::*;
use crate::ids::PROSPEROUS_INNKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prosperous Innkeeper: When this creature enters, create a Treasure token.
// Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPEROUS_INNKEEPER,
        "Prosperous Innkeeper",
        "{1}{G}",
        &["Halfling", "Citizen"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("afr", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
}
