use crate::ids::DIVINE_TRANSFORMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Divine Transformation: Enchant creature
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DIVINE_TRANSFORMATION,
        "Divine Transformation",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
