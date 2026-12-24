use crate::ids::WAR_MAMMOTH;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// War Mammoth: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAR_MAMMOTH, "War Mammoth", "{3}{G}", &["Elephant"], 3, 3)
        .with_keywords(&[Trample])
}
