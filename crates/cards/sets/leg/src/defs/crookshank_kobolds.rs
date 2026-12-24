use crate::ids::CROOKSHANK_KOBOLDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Crookshank Kobolds
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROOKSHANK_KOBOLDS,
        "Crookshank Kobolds",
        "{0}",
        &["Kobold"],
        0,
        1,
    )
    .with_color_indicator(&[Color::Red])
}
