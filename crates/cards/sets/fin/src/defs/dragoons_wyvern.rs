use crate::helpers::*;
use crate::ids::DRAGOONS_WYVERN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragoon's Wyvern: Flying
// When this creature enters, create a 1/1 colorless Hero creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGOONS_WYVERN,
        "Dragoon's Wyvern",
        "{2}{U}",
        &["Drake"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fin", token_ids::HERO_1_1_COLORLESS),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 colorless Hero creature token."),
    )
}
