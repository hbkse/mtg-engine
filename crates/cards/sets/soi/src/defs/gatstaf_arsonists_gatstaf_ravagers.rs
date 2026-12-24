use crate::helpers::*;
use crate::ids::GATSTAF_ARSONISTS_GATSTAF_RAVAGERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Gatstaf Arsonists: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Gatstaf Ravagers: Menace (This creature can't be blocked except by two or more creatures.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATSTAF_ARSONISTS_GATSTAF_RAVAGERS,
        "Gatstaf Arsonists",
        "{4}{R}",
        &["Human", "Werewolf"],
        5,
        4,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            GATSTAF_ARSONISTS_GATSTAF_RAVAGERS,
            "Gatstaf Ravagers",
            "",
            &["Werewolf"],
            6,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Menace])
        .with_ability(werewolf_transform_back()),
    )
}
