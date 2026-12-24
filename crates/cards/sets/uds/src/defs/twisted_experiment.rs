use crate::ids::TWISTED_EXPERIMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Twisted Experiment: Enchant creature
// Enchanted creature gets +3/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TWISTED_EXPERIMENT,
        "Twisted Experiment",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, -1))
}
