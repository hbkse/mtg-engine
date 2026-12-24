use crate::helpers::*;
use crate::ids::REVEL_OF_THE_FALLEN_GOD;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Revel of the Fallen God: Create four 2/2 red and green Satyr creature tokens with haste.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        REVEL_OF_THE_FALLEN_GOD,
        "Revel of the Fallen God",
        "{3}{R}{R}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("jou", token_ids::SATYR_2_2_RED_GREEN), 4).named("created"),
            // The tokens have haste for as long as they exist (611.2a).
            gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
        ]),
    )
}
