use crate::ids::ZODIAC_PIG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Pig: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_PIG, "Zodiac Pig", "{3}{B}", &["Boar"], 3, 3)
        .with_keywords(&[Keyword::Swampwalk])
}
