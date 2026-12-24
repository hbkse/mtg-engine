use crate::ids::GREATAXE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Greataxe: Equipped creature gets +4/+0.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GREATAXE, "Greataxe", "{1}", "{5}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        4,
        0,
    ))
}
