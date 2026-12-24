use crate::ids::RUMBLING_SENTRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rumbling Sentry: When this creature enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMBLING_SENTRY,
        "Rumbling Sentry",
        "{3}{W}{W}",
        &["Giant"],
        3,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
    )
}
