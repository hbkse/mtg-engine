use crate::ids::HOLY_STRENGTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Holy Strength: Enchant creature
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOLY_STRENGTH,
        "Holy Strength",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
