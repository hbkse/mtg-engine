use crate::ids::ALPHA_MYR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Alpha Myr: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALPHA_MYR, "Alpha Myr", "{2}", &["Myr"], 2, 1)
        .also_type(CardType::Artifact)
}
