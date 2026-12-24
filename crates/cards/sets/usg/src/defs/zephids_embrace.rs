use crate::ids::ZEPHIDS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zephid's Embrace: Enchant creature
// Enchanted creature gets +2/+2 and has flying and shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ZEPHIDS_EMBRACE,
        "Zephid's Embrace",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}
