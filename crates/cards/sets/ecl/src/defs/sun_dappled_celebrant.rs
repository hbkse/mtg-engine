use crate::ids::SUN_DAPPLED_CELEBRANT;
use mtg_engine_core::ability::Keyword::{Convoke, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Sun-Dappled Celebrant: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_DAPPLED_CELEBRANT,
        "Sun-Dappled Celebrant",
        "{4}{W}{W}",
        &["Treefolk", "Cleric"],
        5,
        6,
    )
    .with_keywords(&[Convoke, Vigilance])
}
