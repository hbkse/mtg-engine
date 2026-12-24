use crate::helpers::token;
use crate::ids::NOGGLE_ROBBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Noggle Robber: When this creature enters or dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGGLE_ROBBER,
        "Noggle Robber",
        "{1}{R/G}{R/G}",
        &["Noggle", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("ecl", token_ids::TREASURE), 1),
        )
        .with_text("When this creature enters or dies, create a Treasure token."),
    )
}
