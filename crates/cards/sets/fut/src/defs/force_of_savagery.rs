use crate::ids::FORCE_OF_SAVAGERY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Force of Savagery: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORCE_OF_SAVAGERY,
        "Force of Savagery",
        "{2}{G}",
        &["Elemental"],
        8,
        0,
    )
    .with_keywords(&[Keyword::Trample])
}
