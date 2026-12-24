use crate::ids::GREENWOOD_SENTINEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Greenwood Sentinel: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENWOOD_SENTINEL,
        "Greenwood Sentinel",
        "{1}{G}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
}
