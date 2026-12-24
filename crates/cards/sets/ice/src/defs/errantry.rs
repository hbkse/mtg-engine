use crate::ids::ERRANTRY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Errantry: Enchant creature
// Enchanted creature gets +3/+0 and can only attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ERRANTRY, "Errantry", "{1}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AttacksOnlyAlone,
        }))
}
