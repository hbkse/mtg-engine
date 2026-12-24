use crate::ids::FEARFUL_VILLAGER_FEARSOME_WEREWOLF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Fearful Villager: Menace (This creature can't be blocked except by two or more creatures.)
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Fearsome Werewolf: Menace (This creature can't be blocked except by two or more creatures.)
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARFUL_VILLAGER_FEARSOME_WEREWOLF,
        "Fearful Villager",
        "{2}{R}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            FEARFUL_VILLAGER_FEARSOME_WEREWOLF,
            "Fearsome Werewolf",
            "",
            &["Werewolf"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::nightbound()),
    )
}
