use crate::ids::SAGE_OF_SHAILAS_CLAIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Sage of Shaila's Claim: When this creature enters, you get {E}{E}{E} (three energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_SHAILAS_CLAIM,
        "Sage of Shaila's Claim",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
            .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
}
