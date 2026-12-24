use crate::ids::ZODIAC_SNAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Snake: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_SNAKE, "Zodiac Snake", "{2}{B}", &["Snake"], 2, 2)
        .with_keywords(&[Keyword::Swampwalk])
}
