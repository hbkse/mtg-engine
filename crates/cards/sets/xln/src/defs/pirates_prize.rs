use crate::helpers::*;
use crate::ids::PIRATES_PRIZE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pirate's Prize: Draw two cards. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIRATES_PRIZE, "Pirate's Prize", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
        ]),
    )
}
