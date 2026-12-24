use crate::ids::SHADY_TRAVELER_STALKING_PREDATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Shady Traveler: Menace
// Daybound
// // Stalking Predator: Menace
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADY_TRAVELER_STALKING_PREDATOR,
        "Shady Traveler",
        "{2}{B}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            SHADY_TRAVELER_STALKING_PREDATOR,
            "Stalking Predator",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::nightbound()),
    )
}
