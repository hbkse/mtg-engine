use crate::helpers::*;
use crate::ids::TWIN_SILK_SPIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Twin-Silk Spider: Reach
// When this creature enters, create a 1/2 green Spider creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWIN_SILK_SPIDER,
        "Twin-Silk Spider",
        "{2}{G}",
        &["Spider"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mh1", token_ids::SPIDER_1_2_GREEN),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/2 green Spider creature token with reach.",
        ),
    )
}
