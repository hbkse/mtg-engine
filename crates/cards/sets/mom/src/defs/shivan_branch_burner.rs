use crate::ids::SHIVAN_BRANCH_BURNER;
use mtg_engine_core::ability::Keyword::{Convoke, Flying, Haste};
use mtg_engine_core::card::CardDefinition;

// Shivan Branch-Burner: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_BRANCH_BURNER,
        "Shivan Branch-Burner",
        "{5}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Convoke, Flying, Haste])
}
