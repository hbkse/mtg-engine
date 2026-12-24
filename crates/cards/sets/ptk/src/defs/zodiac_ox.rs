use crate::ids::ZODIAC_OX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Ox: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_OX, "Zodiac Ox", "{3}{G}", &["Ox"], 3, 3)
        .with_keywords(&[Keyword::Swampwalk])
}
