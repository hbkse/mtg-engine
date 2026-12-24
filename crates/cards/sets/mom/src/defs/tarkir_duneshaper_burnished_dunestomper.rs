use crate::helpers::*;
use crate::ids::TARKIR_DUNESHAPER_BURNISHED_DUNESTOMPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Tarkir Duneshaper: {4}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either {G} or 2 life.)
// // Burnished Dunestomper: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TARKIR_DUNESHAPER_BURNISHED_DUNESTOMPER,
        "Tarkir Duneshaper",
        "{W}",
        &["Dog", "Warrior"],
        1,
        2,
    )
    .with_ability(transform_ability(
        "{4}{G/P}",
        "{4}{G/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            TARKIR_DUNESHAPER_BURNISHED_DUNESTOMPER,
            "Burnished Dunestomper",
            "",
            &["Phyrexian", "Dog", "Warrior"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Green, Color::White])
        .with_keywords(&[Keyword::Trample]),
    )
}
