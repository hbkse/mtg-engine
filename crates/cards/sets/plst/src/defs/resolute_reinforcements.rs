use crate::helpers::*;
use crate::ids::RESOLUTE_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Resolute Reinforcements: Flash. When this creature enters, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_REINFORCEMENTS,
        "Resolute Reinforcements",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fdn", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Soldier creature token."),
    )
}
