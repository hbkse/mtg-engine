use crate::ids::GOBLIN_WAR_PAINT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin War Paint: Enchant creature
// Enchanted creature gets +2/+2 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GOBLIN_WAR_PAINT,
        "Goblin War Paint",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
