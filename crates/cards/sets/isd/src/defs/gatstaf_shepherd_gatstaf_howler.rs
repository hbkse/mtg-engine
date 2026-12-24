use crate::helpers::*;
use crate::ids::GATSTAF_SHEPHERD_GATSTAF_HOWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Gatstaf Shepherd: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Gatstaf Howler: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATSTAF_SHEPHERD_GATSTAF_HOWLER,
        "Gatstaf Shepherd",
        "{1}{G}",
        &["Human", "Werewolf"],
        2,
        2,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            GATSTAF_SHEPHERD_GATSTAF_HOWLER,
            "Gatstaf Howler",
            "",
            &["Werewolf"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Intimidate])
        .with_ability(werewolf_transform_back()),
    )
}
