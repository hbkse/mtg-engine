use crate::ids::CHARGING_BADGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Charging Badger: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARGING_BADGER, "Charging Badger", "{G}", &["Badger"], 1, 1)
        .with_keywords(&[Keyword::Trample])
}
