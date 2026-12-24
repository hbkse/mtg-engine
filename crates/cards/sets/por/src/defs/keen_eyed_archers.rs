use crate::ids::KEEN_EYED_ARCHERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Keen-Eyed Archers: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEN_EYED_ARCHERS,
        "Keen-Eyed Archers",
        "{2}{W}",
        &["Elf", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
}
