use crate::helpers::*;
use crate::ids::HINTERLAND_LOGGER_TIMBER_SHREDDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Hinterland Logger: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Timber Shredder: Trample
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HINTERLAND_LOGGER_TIMBER_SHREDDER,
        "Hinterland Logger",
        "{1}{G}",
        &["Human", "Werewolf"],
        2,
        1,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            HINTERLAND_LOGGER_TIMBER_SHREDDER,
            "Timber Shredder",
            "",
            &["Werewolf"],
            4,
            2,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Trample])
        .with_ability(werewolf_transform_back()),
    )
}
