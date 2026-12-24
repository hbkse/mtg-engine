use crate::ids::MARSH_BOA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Marsh Boa: Swampwalk
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARSH_BOA, "Marsh Boa", "{G}", &["Snake"], 1, 1)
        .with_keywords(&[Keyword::Swampwalk])
}
