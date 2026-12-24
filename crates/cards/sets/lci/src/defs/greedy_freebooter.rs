use crate::helpers::*;
use crate::ids::GREEDY_FREEBOOTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Greedy Freebooter: When this creature dies, scry 1 and create a Treasure token. (To scry 1, look at the top card of your library. You may put that card on the bottom. A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREEDY_FREEBOOTER,
        "Greedy Freebooter",
        "{B}",
        &["Human", "Pirate"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::scry(1),
            Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
        ]))
        .with_text("When this creature dies, scry 1 and create a Treasure token."),
    )
}
