use crate::ids::SIMIC_INITIATE;
use mtg_engine_core::card::CardDefinition;

// Simic Initiate: Graft 1 (This creature enters with a +1/+1 counter on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIC_INITIATE,
        "Simic Initiate",
        "{G}",
        &["Human", "Mutant"],
        0,
        0,
    )
    .graft(1)
}
