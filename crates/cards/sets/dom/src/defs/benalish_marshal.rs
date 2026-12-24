use crate::helpers::*;
use crate::ids::BENALISH_MARSHAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Benalish Marshal: Other creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_MARSHAL,
        "Benalish Marshal",
        "{W}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
}
