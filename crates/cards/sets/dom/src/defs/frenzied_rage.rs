use crate::ids::FRENZIED_RAGE;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Frenzied Rage: Enchant creature
// Enchanted creature gets +2/+1 and has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FRENZIED_RAGE,
        "Frenzied Rage",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
