use crate::ids::GALLANT_CITIZEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gallant Citizen: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLANT_CITIZEN,
        "Gallant Citizen",
        "{G/W}{G/W}",
        &["Human", "Citizen"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
