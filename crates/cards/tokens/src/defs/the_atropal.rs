use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The Atropal, a legendary 4/4 black God Horror creature token with
/// deathtouch.
pub fn token() -> CardDefinition {
    creature("The Atropal", &[Color::Black], &["God", "Horror"], 4, 4)
        .legendary()
        .with_keywords(&[Deathtouch])
}
