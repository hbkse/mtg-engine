use crate::ids::ZODIAC_HORSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Horse: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_HORSE, "Zodiac Horse", "{3}{G}", &["Horse"], 3, 3)
        .with_keywords(&[Keyword::Islandwalk])
}
