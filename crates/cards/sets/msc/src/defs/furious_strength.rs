use crate::ids::FURIOUS_STRENGTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Furious Strength: Enchant creature
// Enchanted creature gets +2/+2 and has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FURIOUS_STRENGTH,
        "Furious Strength",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
}
