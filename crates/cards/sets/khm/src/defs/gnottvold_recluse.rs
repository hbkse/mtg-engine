use crate::ids::GNOTTVOLD_RECLUSE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Gnottvold Recluse: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNOTTVOLD_RECLUSE,
        "Gnottvold Recluse",
        "{2}{G}",
        &["Spider"],
        4,
        2,
    )
    .with_keywords(&[Reach])
}
