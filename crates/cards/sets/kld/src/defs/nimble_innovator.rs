use crate::ids::NIMBLE_INNOVATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nimble Innovator: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_INNOVATOR,
        "Nimble Innovator",
        "{3}{U}",
        &["Vedalken", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
