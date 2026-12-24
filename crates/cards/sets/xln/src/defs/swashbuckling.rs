use crate::ids::SWASHBUCKLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Swashbuckling: Enchant creature
// Enchanted creature gets +2/+2 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SWASHBUCKLING,
        "Swashbuckling",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
