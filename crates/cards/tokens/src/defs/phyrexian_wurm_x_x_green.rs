use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X green Phyrexian Wurm creature token with trample and toxic 1: the
/// effect that creates it sets its size (rule 111.4;
/// `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Wurm",
        &[Color::Green],
        &["Phyrexian", "Wurm"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::toxic(1))
}
