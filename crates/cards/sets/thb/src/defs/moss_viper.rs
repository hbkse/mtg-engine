use crate::ids::MOSS_VIPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moss Viper: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOSS_VIPER, "Moss Viper", "{G}", &["Snake"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
}
