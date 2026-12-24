use crate::ids::BULL_HIPPO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bull Hippo: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BULL_HIPPO, "Bull Hippo", "{3}{G}", &["Hippo"], 3, 3)
        .with_keywords(&[Keyword::Islandwalk])
}
