use crate::ids::ZODIAC_ROOSTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Rooster: Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_ROOSTER, "Zodiac Rooster", "{1}{G}", &["Bird"], 2, 1)
        .with_keywords(&[Keyword::Plainswalk])
}
