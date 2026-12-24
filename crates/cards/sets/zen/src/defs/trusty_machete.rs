use crate::ids::TRUSTY_MACHETE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Trusty Machete: Equipped creature gets +2/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRUSTY_MACHETE, "Trusty Machete", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
