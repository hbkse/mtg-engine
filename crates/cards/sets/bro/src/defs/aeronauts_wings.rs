use crate::ids::AERONAUTS_WINGS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aeronaut's Wings: Equipped creature gets +1/+0 and has flying.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AERONAUTS_WINGS, "Aeronaut's Wings", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
