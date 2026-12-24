use crate::ids::HEROS_RESOLVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hero's Resolve: Enchant creature
// Enchanted creature gets +1/+5.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HEROS_RESOLVE,
        "Hero's Resolve",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 5))
}
