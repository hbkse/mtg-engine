use crate::ids::GIANT_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Giant Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_SPIDER, "Giant Spider", "{3}{G}", &["Spider"], 2, 4)
        .with_keywords(&[Keyword::Reach])
}
