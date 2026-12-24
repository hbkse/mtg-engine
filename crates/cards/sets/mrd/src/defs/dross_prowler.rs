use crate::ids::DROSS_PROWLER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dross Prowler: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROSS_PROWLER, "Dross Prowler", "{2}{B}", &["Zombie"], 2, 1)
        .with_keywords(&[Keyword::Fear])
}
