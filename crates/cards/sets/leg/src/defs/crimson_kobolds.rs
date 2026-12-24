use crate::ids::CRIMSON_KOBOLDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Crimson Kobolds
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRIMSON_KOBOLDS, "Crimson Kobolds", "{0}", &["Kobold"], 0, 1)
        .with_color_indicator(&[Color::Red])
}
