use crate::helpers::*;
use crate::ids::BROOD_WEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brood Weaver: Reach
// When this creature dies, create a 1/2 green Spider creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROOD_WEAVER, "Brood Weaver", "{3}{G}", &["Spider"], 2, 4)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("mid", token_ids::SPIDER_1_2_GREEN),
                1,
            ))
            .with_text(
                "When this creature dies, create a 1/2 green Spider creature token with reach.",
            ),
        )
}
