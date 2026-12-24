use crate::ids::JACKHAMMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Jackhammer: Equipped creature gets +2/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(JACKHAMMER, "Jackhammer", "{1}{R}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
