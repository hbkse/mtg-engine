use crate::helpers::*;
use crate::ids::DRAGON_TRAINER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragon Trainer: When this creature enters, create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_TRAINER,
        "Dragon Trainer",
        "{3}{R}{R}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fdn", token_ids::DRAGON_4_4_RED_FLYING),
            1,
        ))
        .with_text(
            "When this creature enters, create a 4/4 red Dragon creature token with flying.",
        ),
    )
}
