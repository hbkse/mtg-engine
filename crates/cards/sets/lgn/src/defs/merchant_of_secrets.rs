use crate::ids::MERCHANT_OF_SECRETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Merchant of Secrets: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_OF_SECRETS,
        "Merchant of Secrets",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
