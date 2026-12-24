use crate::ids::FEAST_OF_THE_UNICORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Feast of the Unicorn: Enchant creature
// Enchanted creature gets +4/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEAST_OF_THE_UNICORN,
        "Feast of the Unicorn",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 0))
}
