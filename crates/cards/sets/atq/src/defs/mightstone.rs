use crate::ids::MIGHTSTONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mightstone: Attacking creatures get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIGHTSTONE, "Mightstone", "{4}").with_ability(Ability::anthem(
        ObjectFilter::creature().attacking(),
        1,
        0,
    ))
}
