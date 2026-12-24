use crate::ids::POND_PROPHET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pond Prophet: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POND_PROPHET,
        "Pond Prophet",
        "{G/U}{G/U}",
        &["Frog", "Advisor"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
