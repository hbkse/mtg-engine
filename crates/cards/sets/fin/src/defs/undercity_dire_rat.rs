use crate::helpers::*;
use crate::ids::UNDERCITY_DIRE_RAT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Undercity Dire Rat: Rat Tail — When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_DIRE_RAT,
        "Undercity Dire Rat",
        "{1}{B}",
        &["Rat"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("fin", token_ids::TREASURE), 1))
            .with_text("Rat Tail — When this creature dies, create a Treasure token."),
    )
}
