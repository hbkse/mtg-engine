use crate::ids::PLUMEVEIL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plumeveil: Flash
// Defender, flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLUMEVEIL,
        "Plumeveil",
        "{W/U}{W/U}{W/U}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Defender, Keyword::Flying])
}
