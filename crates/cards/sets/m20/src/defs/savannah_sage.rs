use crate::ids::SAVANNAH_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Savannah Sage: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVANNAH_SAGE,
        "Savannah Sage",
        "{1}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
