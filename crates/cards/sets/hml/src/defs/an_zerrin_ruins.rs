use crate::helpers::ice_age::doesnt_untap;
use crate::ids::AN_ZERRIN_RUINS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// An-Zerrin Ruins: As this enchantment enters, choose a creature type.
// Creatures of the chosen type don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AN_ZERRIN_RUINS, "An-Zerrin Ruins", "{2}{R}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(doesnt_untap(ObjectFilter::creature().chosen_type()))
}
