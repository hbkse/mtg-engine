use crate::ids::SERRAS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Serra's Embrace: Enchant creature
// Enchanted creature gets +2/+2 and has flying and vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SERRAS_EMBRACE,
        "Serra's Embrace",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
