use crate::helpers::*;
use crate::ids::GUARDED_HEIR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Guarded Heir: Lifelink. When this creature enters, create two 3/3 white Knight creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDED_HEIR,
        "Guarded Heir",
        "{5}{W}",
        &["Human", "Noble"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fdn", token_ids::KNIGHT_3_3_WHITE),
            2,
        ))
        .with_text("When this creature enters, create two 3/3 white Knight creature tokens."),
    )
}
