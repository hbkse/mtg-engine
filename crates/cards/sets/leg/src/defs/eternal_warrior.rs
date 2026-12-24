use crate::ids::ETERNAL_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Eternal Warrior: Enchant creature
// Enchanted creature has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ETERNAL_WARRIOR,
        "Eternal Warrior",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
