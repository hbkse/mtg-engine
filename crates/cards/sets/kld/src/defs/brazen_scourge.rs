use crate::ids::BRAZEN_SCOURGE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Brazen Scourge: Haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_SCOURGE,
        "Brazen Scourge",
        "{1}{R}{R}",
        &["Gremlin"],
        3,
        3,
    )
    .with_keywords(&[Haste])
}
