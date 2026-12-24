use crate::ids::MANTLE_OF_WEBS;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mantle of Webs: Enchant creature
// Enchanted creature gets +1/+3 and has reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MANTLE_OF_WEBS,
        "Mantle of Webs",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
}
