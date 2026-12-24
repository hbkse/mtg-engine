use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste, Lifelink, Trample, Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// "Mechtitan, a legendary 10/10 Construct artifact creature token with
/// flying, vigilance, trample, lifelink, and haste that's all colors"
/// (rule 105.1: white, blue, black, red and green).
pub fn token() -> CardDefinition {
    creature(
        "Mechtitan",
        &[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ],
        &["Construct"],
        10,
        10,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying, Vigilance, Trample, Lifelink, Haste])
}
