use crate::ids::ICEHIDE_GOLEM;
use mtg_engine_core::card::*;

// Icehide Golem: ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICEHIDE_GOLEM, "Icehide Golem", "{S}", &["Golem"], 2, 2)
        .also_type(CardType::Artifact)
        .with_supertype(Supertype::Snow)
}
