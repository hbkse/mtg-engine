use crate::ids::MARKED_BY_HONOR;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Marked by Honor: Enchant creature
// Enchanted creature gets +2/+2 and has vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARKED_BY_HONOR,
        "Marked by Honor",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
