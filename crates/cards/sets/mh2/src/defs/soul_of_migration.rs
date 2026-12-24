use crate::helpers::*;
use crate::ids::SOUL_OF_MIGRATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soul of Migration: Flying
// When this creature enters, create two 1/1 white Bird creature tokens with flying.
// Evoke {3}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_OF_MIGRATION,
        "Soul of Migration",
        "{5}{W}{W}",
        &["Elemental"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mh2", token_ids::BIRD_1_1_WHITE),
            2,
        ))
        .with_text(
            "When this creature enters, create two 1/1 white Bird creature tokens with flying.",
        ),
    )
    .evoke("{3}{W}")
}
