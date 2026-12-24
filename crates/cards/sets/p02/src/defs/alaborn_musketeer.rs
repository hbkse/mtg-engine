use crate::ids::ALABORN_MUSKETEER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Alaborn Musketeer: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABORN_MUSKETEER,
        "Alaborn Musketeer",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Reach])
}
