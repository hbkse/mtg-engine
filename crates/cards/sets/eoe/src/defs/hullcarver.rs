use crate::ids::HULLCARVER;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Hullcarver: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULLCARVER,
        "Hullcarver",
        "{B}",
        &["Robot", "Assassin"],
        1,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Deathtouch])
}
