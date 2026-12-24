use crate::ids::SHAMAN_OF_SPRING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shaman of Spring: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMAN_OF_SPRING,
        "Shaman of Spring",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
