use crate::ids::PLATED_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plated Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLATED_SPIDER, "Plated Spider", "{4}{G}", &["Spider"], 4, 4)
        .with_keywords(&[Keyword::Reach])
}
