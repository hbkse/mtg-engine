use crate::ids::WINGS_OF_AESTHIR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wings of Aesthir: Enchant creature
// Enchanted creature gets +1/+0 and has flying and first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WINGS_OF_AESTHIR,
        "Wings of Aesthir",
        "{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
