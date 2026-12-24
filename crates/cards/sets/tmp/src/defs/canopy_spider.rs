use crate::ids::CANOPY_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Canopy Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPY_SPIDER, "Canopy Spider", "{1}{G}", &["Spider"], 1, 3)
        .with_keywords(&[Keyword::Reach])
}
