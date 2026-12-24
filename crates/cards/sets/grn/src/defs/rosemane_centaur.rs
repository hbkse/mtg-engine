use crate::ids::ROSEMANE_CENTAUR;
use mtg_engine_core::ability::Keyword::{Convoke, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Rosemane Centaur: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSEMANE_CENTAUR,
        "Rosemane Centaur",
        "{3}{G}{W}",
        &["Centaur", "Soldier"],
        4,
        4,
    )
    .with_keywords(&[Convoke, Vigilance])
}
