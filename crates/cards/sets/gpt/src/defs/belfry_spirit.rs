use crate::helpers::*;
use crate::ids::BELFRY_SPIRIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Belfry Spirit: Flying
// Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, create two 1/1 black Bat creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELFRY_SPIRIT,
        "Belfry Spirit",
        "{3}{W}{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![],
        Effect::create_tokens(token("gpt", token_ids::BAT_1_1_BLACK), 2),
        "When this creature enters or the creature it haunts dies, create two 1/1 black Bat creature tokens with flying.",
    )
}
