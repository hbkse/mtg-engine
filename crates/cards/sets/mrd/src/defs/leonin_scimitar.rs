use crate::ids::LEONIN_SCIMITAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leonin Scimitar: Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LEONIN_SCIMITAR, "Leonin Scimitar", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
