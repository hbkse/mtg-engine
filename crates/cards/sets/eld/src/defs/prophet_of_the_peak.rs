use crate::ids::PROPHET_OF_THE_PEAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Prophet of the Peak: When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPHET_OF_THE_PEAK,
        "Prophet of the Peak",
        "{6}",
        &["Cat"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
