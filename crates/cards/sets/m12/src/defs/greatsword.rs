use crate::ids::GREATSWORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Greatsword: Equipped creature gets +3/+0.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GREATSWORD, "Greatsword", "{3}", "{3}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        3,
        0,
    ))
}
