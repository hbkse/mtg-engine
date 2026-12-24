use crate::ids::STEELY_RESOLVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Steely Resolve: As this enchantment enters, choose a creature type.
// Creatures of the chosen type have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STEELY_RESOLVE, "Steely Resolve", "{1}{G}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::grant(
            ObjectFilter::creature().chosen_type(),
            Keyword::Shroud,
        ))
}
