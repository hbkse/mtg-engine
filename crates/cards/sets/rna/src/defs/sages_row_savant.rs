use crate::ids::SAGES_ROW_SAVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sage's Row Savant: When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGES_ROW_SAVANT,
        "Sage's Row Savant",
        "{1}{U}",
        &["Vedalken", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
