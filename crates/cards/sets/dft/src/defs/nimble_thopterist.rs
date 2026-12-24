use crate::helpers::*;
use crate::ids::NIMBLE_THOPTERIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nimble Thopterist: When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_THOPTERIST,
        "Nimble Thopterist",
        "{3}{U}",
        &["Vedalken", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
