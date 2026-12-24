use crate::ids::LION_UMBRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lion Umbra: Enchant modified creature (Equipment, Auras its controller controls, and counters are modifications.)
// Enchanted creature gets +3/+3 and has reach and vigilance.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LION_UMBRA,
        "Lion Umbra",
        "{G}{G}",
        ObjectFilter::creature().modified(true),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(Ability::umbra_armor())
}
