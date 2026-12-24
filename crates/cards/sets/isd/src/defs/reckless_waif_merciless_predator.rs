use crate::helpers::*;
use crate::ids::RECKLESS_WAIF_MERCILESS_PREDATOR;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Reckless Waif: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Merciless Predator: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_WAIF_MERCILESS_PREDATOR,
        "Reckless Waif",
        "{R}",
        &["Human", "Rogue", "Werewolf"],
        1,
        1,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            RECKLESS_WAIF_MERCILESS_PREDATOR,
            "Merciless Predator",
            "",
            &["Werewolf"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(werewolf_transform_back()),
    )
}
