use crate::ids::ZODIAC_DOG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zodiac Dog: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_DOG, "Zodiac Dog", "{2}{R}", &["Dog"], 2, 2)
        .with_keywords(&[Keyword::Mountainwalk])
}
