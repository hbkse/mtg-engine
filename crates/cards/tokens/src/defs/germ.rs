use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/0 black Phyrexian Germ creature token (rule 702.92a: living weapon's
/// Germ; the printed token data lacks the Phyrexian type, 111.4).
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Germ",
        &[Color::Black],
        &["Phyrexian", "Germ"],
        0,
        0,
    )
}
