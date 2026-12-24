use crate::ids::JORAGA_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Joraga Visionary: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JORAGA_VISIONARY,
        "Joraga Visionary",
        "{3}{G}",
        &["Elf", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
