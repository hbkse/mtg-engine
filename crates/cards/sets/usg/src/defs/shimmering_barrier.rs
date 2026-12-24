use crate::ids::SHIMMERING_BARRIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Shimmering Barrier: Defender (This creature can't attack.)
// First strike
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMMERING_BARRIER,
        "Shimmering Barrier",
        "{1}{W}",
        &["Wall"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::cycling("{2}"))
}
