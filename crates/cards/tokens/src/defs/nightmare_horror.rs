use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A black Nightmare Horror creature token whose power and toughness the effect creating it sets (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Nightmare Horror",
        &[Color::Black],
        &["Nightmare", "Horror"],
        0,
        0,
    )
    .star_pt(true, true)
}
