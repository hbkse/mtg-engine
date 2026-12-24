use crate::ids::HONEY_MAMMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Honey Mammoth: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONEY_MAMMOTH,
        "Honey Mammoth",
        "{4}{G}{G}",
        &["Elephant"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
