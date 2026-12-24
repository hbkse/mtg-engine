use crate::helpers::token;
use crate::ids::FOGGY_SWAMP_SPIRIT_KEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Foggy Swamp Spirit Keeper: Lifelink
// Whenever you draw your second card each turn, create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOGGY_SWAMP_SPIRIT_KEEPER,
        "Foggy Swamp Spirit Keeper",
        "{1}{U}{B}",
        &["Human", "Druid", "Ally"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\""),
    )
}
