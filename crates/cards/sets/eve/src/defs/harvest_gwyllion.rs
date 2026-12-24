use crate::ids::HARVEST_GWYLLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Harvest Gwyllion: Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVEST_GWYLLION,
        "Harvest Gwyllion",
        "{2}{W/B}{W/B}",
        &["Hag"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Wither])
}
