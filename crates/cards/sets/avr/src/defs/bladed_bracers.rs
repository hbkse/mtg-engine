use crate::ids::BLADED_BRACERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bladed Bracers: Equipped creature gets +1/+1.
// As long as equipped creature is a Human or an Angel, it has vigilance.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLADED_BRACERS, "Bladed Bracers", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(
            ObjectFilter::attached().subtype("Human").subtype("Angel"),
            Keyword::Vigilance,
        ))
}
