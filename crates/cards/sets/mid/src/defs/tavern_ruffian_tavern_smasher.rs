use crate::ids::TAVERN_RUFFIAN_TAVERN_SMASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Tavern Ruffian: Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Tavern Smasher: Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAVERN_RUFFIAN_TAVERN_SMASHER,
        "Tavern Ruffian",
        "{3}{R}",
        &["Human", "Warrior", "Werewolf"],
        2,
        5,
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            TAVERN_RUFFIAN_TAVERN_SMASHER,
            "Tavern Smasher",
            "",
            &["Werewolf"],
            6,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::nightbound()),
    )
}
