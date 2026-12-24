use crate::ids::HITCHCLAW_RECLUSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hitchclaw Recluse: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HITCHCLAW_RECLUSE,
        "Hitchclaw Recluse",
        "{2}{G}",
        &["Spider"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
