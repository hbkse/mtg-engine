use crate::ids::WARY_OKAPI;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Wary Okapi: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARY_OKAPI, "Wary Okapi", "{2}{G}", &["Antelope"], 3, 2)
        .with_keywords(&[Vigilance])
}
