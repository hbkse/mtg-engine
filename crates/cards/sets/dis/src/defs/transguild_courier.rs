use crate::ids::TRANSGUILD_COURIER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

// Transguild Courier: Transguild Courier is all colors.
pub fn card() -> CardDefinition {
    // Rule 105.3 / 604.3: a characteristic-defining ability that holds in
    // every zone, as a color indicator does.
    CardDefinition::creature(
        TRANSGUILD_COURIER,
        "Transguild Courier",
        "{4}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_color_indicator(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ])
}
