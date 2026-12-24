use crate::ids::SKYBLADE_OF_THE_LEGION;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Skyblade of the Legion: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYBLADE_OF_THE_LEGION,
        "Skyblade of the Legion",
        "{1}{W}",
        &["Vampire", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Flying])
}
