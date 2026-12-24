use crate::ids::ARCBOUND_SLASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Arcbound Slasher: Modular 4 (This creature enters with four +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
// Riot (This creature enters with your choice of an additional +1/+1 counter or haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_SLASHER,
        "Arcbound Slasher",
        "{4}{R}",
        &["Cat"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .modular(4)
    .with_ability(Ability::riot())
}
