use crate::helpers::*;
use crate::ids::VILLAGE_MESSENGER_MOONRISE_INTRUDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Village Messenger: Haste
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Moonrise Intruder: Menace (This creature can't be blocked except by two or more creatures.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_MESSENGER_MOONRISE_INTRUDER,
        "Village Messenger",
        "{R}",
        &["Human", "Werewolf"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            VILLAGE_MESSENGER_MOONRISE_INTRUDER,
            "Moonrise Intruder",
            "",
            &["Werewolf"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Menace])
        .with_ability(werewolf_transform_back()),
    )
}
