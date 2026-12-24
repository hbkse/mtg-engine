use crate::helpers::*;
use crate::ids::CONVICTED_KILLER_BRANDED_HOWLER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Convicted Killer: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Branded Howler: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONVICTED_KILLER_BRANDED_HOWLER,
        "Convicted Killer",
        "{2}{R}",
        &["Human", "Werewolf"],
        2,
        2,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            CONVICTED_KILLER_BRANDED_HOWLER,
            "Branded Howler",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(werewolf_transform_back()),
    )
}
