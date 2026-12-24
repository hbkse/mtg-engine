use crate::helpers::*;
use crate::ids::SEA_GATE_COLOSSUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Sea Gate Colossus: This spell costs {1} less to cast for each creature in your party.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_GATE_COLOSSUS,
        "Sea Gate Colossus",
        "{7}",
        &["Golem", "Warrior"],
        7,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::CostsLessBy(party_size()))
}
