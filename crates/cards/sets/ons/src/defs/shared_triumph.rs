use crate::ids::SHARED_TRIUMPH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Shared Triumph: As this enchantment enters, choose a creature type.
// Creatures of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHARED_TRIUMPH, "Shared Triumph", "{1}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().chosen_type(),
            1,
            1,
        ))
}
