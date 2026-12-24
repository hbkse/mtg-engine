use crate::helpers::*;
use crate::ids::ENLIGHTENED_MANIAC;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Enlightened Maniac: When this creature enters, create a 3/2 colorless Eldrazi Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENLIGHTENED_MANIAC,
        "Enlightened Maniac",
        "{3}{U}",
        &["Human"],
        0,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("emn", token_ids::ELDRAZI_HORROR),
            1,
        ))
        .with_text(
            "When this creature enters, create a 3/2 colorless Eldrazi Horror creature token.",
        ),
    )
}
