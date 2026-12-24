use crate::helpers::*;
use crate::ids::HOWLING_GIANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Howling Giant: Reach (This creature can block creatures with flying.)
// When this creature enters, create two 2/2 green Wolf creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLING_GIANT,
        "Howling Giant",
        "{5}{G}{G}",
        &["Giant", "Druid"],
        5,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m20", token_ids::WOLF_2_2_GREEN),
            2,
        ))
        .with_text("When this creature enters, create two 2/2 green Wolf creature tokens."),
    )
}
