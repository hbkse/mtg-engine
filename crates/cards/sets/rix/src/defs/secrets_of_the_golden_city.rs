use crate::ids::SECRETS_OF_THE_GOLDEN_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Secrets of the Golden City: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Draw two cards. If you have the city's blessing, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SECRETS_OF_THE_GOLDEN_CITY,
        "Secrets of the Golden City",
        "{1}{U}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // Rule 702.131a: ascend is the spell's first instruction.
            Effect::ascend(),
            Effect::if_else(
                Condition::citys_blessing(),
                Effect::draw(3),
                Effect::draw(2),
            ),
        ]),
    )
}
