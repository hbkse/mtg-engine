use crate::helpers::*;
use crate::ids::AVIATION_PIONEER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aviation Pioneer: When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVIATION_PIONEER,
        "Aviation Pioneer",
        "{2}{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("m19", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
