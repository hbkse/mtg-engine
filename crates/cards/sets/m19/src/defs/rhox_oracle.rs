use crate::ids::RHOX_ORACLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rhox Oracle: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_ORACLE,
        "Rhox Oracle",
        "{4}{G}",
        &["Rhino", "Monk"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
