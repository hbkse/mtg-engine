use crate::helpers::*;
use crate::ids::VILLAGE_WATCH_VILLAGE_REAVERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Village Watch: Haste
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Village Reavers: Wolves and Werewolves you control have haste.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_WATCH_VILLAGE_REAVERS,
        "Village Watch",
        "{4}{R}",
        &["Human", "Werewolf"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            VILLAGE_WATCH_VILLAGE_REAVERS,
            "Village Reavers",
            "",
            &["Werewolf"],
            5,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .you_control()
                .with(Predicate::Subtype(strings(&["Wolf", "Werewolf"]))),
            Keyword::Haste,
        ))
        .with_ability(Ability::nightbound()),
    )
}
