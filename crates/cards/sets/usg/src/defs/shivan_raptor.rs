use crate::ids::SHIVAN_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Shivan Raptor: First strike, haste
// Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_RAPTOR,
        "Shivan Raptor",
        "{2}{R}",
        &["Dinosaur"],
        3,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(Ability::echo("{2}{R}"))
}
