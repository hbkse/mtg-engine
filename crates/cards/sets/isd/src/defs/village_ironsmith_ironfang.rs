use crate::helpers::*;
use crate::ids::VILLAGE_IRONSMITH_IRONFANG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Village Ironsmith: First strike
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Ironfang: First strike
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_IRONSMITH_IRONFANG,
        "Village Ironsmith",
        "{1}{R}",
        &["Human", "Werewolf"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            VILLAGE_IRONSMITH_IRONFANG,
            "Ironfang",
            "",
            &["Werewolf"],
            3,
            1,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(werewolf_transform_back()),
    )
}
