use crate::ids::UNTAMED_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Untamed Hunger: Enchant creature. Enchanted creature gets +2/+1 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNTAMED_HUNGER,
        "Untamed Hunger",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
