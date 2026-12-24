use crate::ids::CANYON_WILDCAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Canyon Wildcat: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANYON_WILDCAT, "Canyon Wildcat", "{1}{R}", &["Cat"], 2, 1)
        .with_keywords(&[Keyword::Mountainwalk])
}
