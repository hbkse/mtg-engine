use crate::helpers::*;
use crate::ids::GALEDRIFTER_WAILDRIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Galedrifter: Flying
// Disturb {4}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Waildrifter: Flying
// If Waildrifter would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALEDRIFTER_WAILDRIFTER,
        "Galedrifter",
        "{3}{U}",
        &["Hippogriff"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::disturb("{4}{U}"))
    .with_back_face(
        CardDefinition::creature(
            GALEDRIFTER_WAILDRIFTER,
            "Waildrifter",
            "",
            &["Hippogriff", "Spirit"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(exile_instead_of_graveyard()),
    )
}
