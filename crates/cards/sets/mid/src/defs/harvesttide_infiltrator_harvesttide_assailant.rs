use crate::ids::HARVESTTIDE_INFILTRATOR_HARVESTTIDE_ASSAILANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Harvesttide Infiltrator: Trample
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Harvesttide Assailant: Trample
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTTIDE_INFILTRATOR_HARVESTTIDE_ASSAILANT,
        "Harvesttide Infiltrator",
        "{2}{R}",
        &["Human", "Werewolf"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            HARVESTTIDE_INFILTRATOR_HARVESTTIDE_ASSAILANT,
            "Harvesttide Assailant",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::nightbound()),
    )
}
