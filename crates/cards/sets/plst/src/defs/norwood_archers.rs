use crate::ids::NORWOOD_ARCHERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Norwood Archers: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORWOOD_ARCHERS,
        "Norwood Archers",
        "{3}{G}",
        &["Elf", "Archer"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
}
