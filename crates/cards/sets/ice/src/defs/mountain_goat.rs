use crate::ids::MOUNTAIN_GOAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mountain Goat: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOUNTAIN_GOAT, "Mountain Goat", "{R}", &["Goat"], 1, 1)
        .with_keywords(&[Keyword::Mountainwalk])
}
