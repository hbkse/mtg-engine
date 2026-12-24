use crate::ids::KOMODO_RHINO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Komodo Rhino: Trample (This creature can deal excess combat damage to the player it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOMODO_RHINO,
        "Komodo Rhino",
        "{3}{R}",
        &["Lizard", "Rhino"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Trample])
}
