use crate::ids::KINDLY_CUSTOMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kindly Customer: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINDLY_CUSTOMER,
        "Kindly Customer",
        "{1}{W}",
        &["Human", "Citizen"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
