use crate::ids::RALLY_THE_RANKS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rally the Ranks: As this enchantment enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RALLY_THE_RANKS, "Rally the Ranks", "{1}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().chosen_type(),
            1,
            1,
        ))
}
