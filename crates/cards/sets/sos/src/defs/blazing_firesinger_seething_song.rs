use crate::ids::BLAZING_FIRESINGER_SEETHING_SONG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Blazing Firesinger: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Seething Song: Add {R}{R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_FIRESINGER_SEETHING_SONG,
        "Blazing Firesinger",
        "{2}{R}",
        &["Dwarf", "Bard"],
        2,
        3,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::instant(BLAZING_FIRESINGER_SEETHING_SONG, "Seething Song", "{2}{R}")
            .spell(vec![], Effect::produce(ManaProduce::Fixed(vec![Red; 5]))),
    )
}
