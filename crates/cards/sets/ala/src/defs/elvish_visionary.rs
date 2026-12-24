use crate::ids::ELVISH_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elvish Visionary: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_VISIONARY,
        "Elvish Visionary",
        "{1}{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
