use crate::ids::FAERIE_INVADERS;
use mtg_engine_core::ability::Keyword::{Flash, Flying};
use mtg_engine_core::card::CardDefinition;

// Faerie Invaders: Flash (You may cast this spell any time you could cast an instant.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_INVADERS,
        "Faerie Invaders",
        "{4}{U}",
        &["Faerie", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Flash, Flying])
}
