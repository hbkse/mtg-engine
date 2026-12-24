use crate::ids::BATTLE_HURDA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Battle Hurda: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLE_HURDA, "Battle Hurda", "{4}{W}", &["Giant"], 3, 3)
        .with_keywords(&[Keyword::FirstStrike])
}
