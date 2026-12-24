use crate::ids::SUNTOUCHED_MYR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Suntouched Myr: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNTOUCHED_MYR, "Suntouched Myr", "{3}", &["Myr"], 0, 0)
        .also_type(CardType::Artifact)
        .sunburst()
}
