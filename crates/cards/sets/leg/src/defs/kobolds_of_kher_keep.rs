use crate::ids::KOBOLDS_OF_KHER_KEEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Kobolds of Kher Keep
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOBOLDS_OF_KHER_KEEP,
        "Kobolds of Kher Keep",
        "{0}",
        &["Kobold"],
        0,
        1,
    )
    .with_color_indicator(&[Color::Red])
}
