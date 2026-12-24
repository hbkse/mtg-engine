use crate::ids::AMBUSH_VIPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ambush Viper: Flash
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBUSH_VIPER, "Ambush Viper", "{1}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Deathtouch])
}
