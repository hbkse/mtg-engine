use crate::ids::ZODIAC_TIGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Tiger: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_TIGER, "Zodiac Tiger", "{2}{G}{G}", &["Cat"], 3, 4)
        .with_keywords(&[Keyword::Forestwalk])
}
