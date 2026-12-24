use crate::ids::ENGINEERED_PLAGUE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Engineered Plague: As this enchantment enters, choose a creature type.
// All creatures of the chosen type get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENGINEERED_PLAGUE, "Engineered Plague", "{2}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().chosen_type(),
            -1,
            -1,
        ))
}
