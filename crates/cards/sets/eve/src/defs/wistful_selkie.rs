use crate::ids::WISTFUL_SELKIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wistful Selkie: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WISTFUL_SELKIE,
        "Wistful Selkie",
        "{G/U}{G/U}{G/U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
