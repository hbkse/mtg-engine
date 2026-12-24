use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Changeling, Deathtouch};
use mtg_engine_core::card::CardDefinition;

/// An X/X colorless Shapeshifter creature token with changeling and
/// deathtouch: the effect that creates it sets its size (rule 111.4;
/// `Effect::sized_tokens`).
pub fn token() -> CardDefinition {
    creature("Shapeshifter", &[], &["Shapeshifter"], 0, 0)
        .with_keywords(&[Changeling, Deathtouch])
        .star_pt(true, true)
}
