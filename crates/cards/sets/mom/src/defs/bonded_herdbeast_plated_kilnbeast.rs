use crate::helpers::*;
use crate::ids::BONDED_HERDBEAST_PLATED_KILNBEAST;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Bonded Herdbeast: {4}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either {R} or 2 life.)
// // Plated Kilnbeast: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONDED_HERDBEAST_PLATED_KILNBEAST,
        "Bonded Herdbeast",
        "{4}{G}",
        &["Beast"],
        4,
        5,
    )
    .with_ability(transform_ability(
        "{4}{R/P}",
        "{4}{R/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            BONDED_HERDBEAST_PLATED_KILNBEAST,
            "Plated Kilnbeast",
            "",
            &["Phyrexian", "Beast"],
            7,
            5,
        )
        .with_color_indicator(&[Color::Green, Color::Red])
        .with_keywords(&[Menace]),
    )
}
