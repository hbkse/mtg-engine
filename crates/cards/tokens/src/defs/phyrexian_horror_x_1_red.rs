use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/1 red Phyrexian Horror creature token with trample and haste: the
/// effect that creates it sets its power (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Horror",
        &[Color::Red],
        &["Phyrexian", "Horror"],
        0,
        1,
    )
    .star_pt(true, false)
    .with_keywords(&[Trample, Haste])
}
