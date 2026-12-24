use crate::helpers::*;
use crate::ids::SOLITARY_HUNTER_ONE_OF_THE_PACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Solitary Hunter: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // One of the Pack: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLITARY_HUNTER_ONE_OF_THE_PACK,
        "Solitary Hunter",
        "{3}{G}",
        &["Human", "Warrior", "Werewolf"],
        3,
        4,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            SOLITARY_HUNTER_ONE_OF_THE_PACK,
            "One of the Pack",
            "",
            &["Werewolf"],
            5,
            6,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(werewolf_transform_back()),
    )
}
