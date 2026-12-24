use crate::ids::ROVING_HARPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Roving Harper: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROVING_HARPER,
        "Roving Harper",
        "{2}{W}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
