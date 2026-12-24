use crate::ids::GIANT_SPECTACLE;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Giant Spectacle: Enchant creature
// Enchanted creature gets +2/+1 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIANT_SPECTACLE,
        "Giant Spectacle",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
