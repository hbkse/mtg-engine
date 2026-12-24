use crate::ids::OMEGA_MYR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Omega Myr: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OMEGA_MYR, "Omega Myr", "{2}", &["Myr"], 1, 2)
        .also_type(CardType::Artifact)
}
