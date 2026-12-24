use crate::ids::ZODIAC_RAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Rat: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_RAT, "Zodiac Rat", "{B}", &["Rat"], 1, 1)
        .with_keywords(&[Keyword::Swampwalk])
}
