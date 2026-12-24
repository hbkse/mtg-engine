use crate::ids::SUPPRESSION_FIELD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Suppression Field: Activated abilities cost {2} more to activate unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUPPRESSION_FIELD, "Suppression Field", "{1}{W}").with_ability(
        Ability::Static(
            StaticAbility::activation_cost_increase(ObjectFilter::in_zone(FilterZone::Any), "{2}")
                .unless_mana_abilities(),
        ),
    )
}
