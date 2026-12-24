use crate::ids::ZODIAC_RABBIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Rabbit: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_RABBIT, "Zodiac Rabbit", "{G}", &["Rabbit"], 1, 1)
        .with_keywords(&[Keyword::Forestwalk])
}
