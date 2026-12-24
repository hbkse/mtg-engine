use crate::ids::PROSTHETIC_INJECTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Prosthetic Injector: Equipped creature gets +0/+2 and has toxic 1. (Players dealt combat damage by equipped creature also get a poison counter.)
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PROSTHETIC_INJECTOR, "Prosthetic Injector", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::toxic(1)),
        }))
}
