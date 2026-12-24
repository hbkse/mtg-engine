use crate::ids::RAZORTOOTH_RATS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Razortooth Rats: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAZORTOOTH_RATS, "Razortooth Rats", "{2}{B}", &["Rat"], 2, 1)
        .with_keywords(&[Keyword::Fear])
}
