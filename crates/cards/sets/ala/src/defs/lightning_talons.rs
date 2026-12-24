use crate::ids::LIGHTNING_TALONS;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lightning Talons: Enchant creature
// Enchanted creature gets +3/+0 and has first strike. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIGHTNING_TALONS,
        "Lightning Talons",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
