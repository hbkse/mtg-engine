use crate::helpers::*;
use crate::ids::HARRIED_SPEARGUARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Harried Spearguard: Haste
// When this creature dies, create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARRIED_SPEARGUARD,
        "Harried Spearguard",
        "{R}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 black Rat creature token with \"This token can't block.\""),
    )
}
