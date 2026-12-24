use crate::ids::TAOIST_HERMIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Taoist Hermit: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAOIST_HERMIT,
        "Taoist Hermit",
        "{2}{G}",
        &["Human", "Mystic"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Hexproof])
}
