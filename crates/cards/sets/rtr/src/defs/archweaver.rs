use crate::ids::ARCHWEAVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;

// Archweaver: Reach, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHWEAVER, "Archweaver", "{5}{G}{G}", &["Spider"], 5, 5)
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
}
