use crate::ids::VULPINE_GOLIATH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vulpine Goliath: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULPINE_GOLIATH,
        "Vulpine Goliath",
        "{4}{G}{G}",
        &["Fox"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Trample])
}
