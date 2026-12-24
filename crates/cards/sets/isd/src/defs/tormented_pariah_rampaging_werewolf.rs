use crate::helpers::*;
use crate::ids::TORMENTED_PARIAH_RAMPAGING_WEREWOLF;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Tormented Pariah: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Rampaging Werewolf: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORMENTED_PARIAH_RAMPAGING_WEREWOLF,
        "Tormented Pariah",
        "{3}{R}",
        &["Human", "Warrior", "Werewolf"],
        3,
        2,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            TORMENTED_PARIAH_RAMPAGING_WEREWOLF,
            "Rampaging Werewolf",
            "",
            &["Werewolf"],
            6,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(werewolf_transform_back()),
    )
}
