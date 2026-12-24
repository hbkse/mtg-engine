use crate::ids::ADULT_GOLD_DRAGON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Adult Gold Dragon: Flying, lifelink, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADULT_GOLD_DRAGON,
        "Adult Gold Dragon",
        "{3}{R}{W}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink, Keyword::Haste])
}
