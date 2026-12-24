use crate::ids::TIRELESS_HAULER_DIRE_STRAIN_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Tireless Hauler: Vigilance
// Daybound
// // Dire-Strain Brawler: Vigilance
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIRELESS_HAULER_DIRE_STRAIN_BRAWLER,
        "Tireless Hauler",
        "{4}{G}",
        &["Human", "Werewolf"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            TIRELESS_HAULER_DIRE_STRAIN_BRAWLER,
            "Dire-Strain Brawler",
            "",
            &["Werewolf"],
            6,
            6,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::nightbound()),
    )
}
