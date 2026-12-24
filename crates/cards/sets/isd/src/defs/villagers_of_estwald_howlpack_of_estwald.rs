use crate::helpers::*;
use crate::ids::VILLAGERS_OF_ESTWALD_HOWLPACK_OF_ESTWALD;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Villagers of Estwald: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Howlpack of Estwald: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGERS_OF_ESTWALD_HOWLPACK_OF_ESTWALD,
        "Villagers of Estwald",
        "{2}{G}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            VILLAGERS_OF_ESTWALD_HOWLPACK_OF_ESTWALD,
            "Howlpack of Estwald",
            "",
            &["Werewolf"],
            4,
            6,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(werewolf_transform_back()),
    )
}
