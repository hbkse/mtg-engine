use crate::ids::RIVER_BEAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// River Bear: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_BEAR, "River Bear", "{3}{G}", &["Bear"], 3, 3)
        .with_keywords(&[Keyword::Islandwalk])
}
