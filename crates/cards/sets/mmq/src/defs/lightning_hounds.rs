use crate::ids::LIGHTNING_HOUNDS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lightning Hounds: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_HOUNDS,
        "Lightning Hounds",
        "{2}{R}{R}",
        &["Dog"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
