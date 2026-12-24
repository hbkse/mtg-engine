use crate::ids::ROGRAKH_SON_OF_ROHGAHH;
use mtg_engine_core::ability::Keyword::{FirstStrike, Menace, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Rograkh, Son of Rohgahh: First strike, menace, trample
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROGRAKH_SON_OF_ROHGAHH,
        "Rograkh, Son of Rohgahh",
        "{0}",
        &["Kobold", "Warrior"],
        0,
        1,
    )
    .with_color_indicator(&[Color::Red])
    .legendary()
    .with_keywords(&[
        FirstStrike,
        Menace,
        Trample,
        mtg_engine_core::ability::Keyword::Partner,
    ])
}
