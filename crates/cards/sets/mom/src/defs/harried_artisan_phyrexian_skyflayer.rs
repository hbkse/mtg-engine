use crate::helpers::*;
use crate::ids::HARRIED_ARTISAN_PHYREXIAN_SKYFLAYER;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Harried Artisan: Haste
// {3}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either {W} or 2 life.)
// // Phyrexian Skyflayer: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARRIED_ARTISAN_PHYREXIAN_SKYFLAYER,
        "Harried Artisan",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(transform_ability(
        "{3}{W/P}",
        "{3}{W/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            HARRIED_ARTISAN_PHYREXIAN_SKYFLAYER,
            "Phyrexian Skyflayer",
            "",
            &["Phyrexian", "Artificer"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Red, Color::White])
        .with_keywords(&[Flying, Haste]),
    )
}
