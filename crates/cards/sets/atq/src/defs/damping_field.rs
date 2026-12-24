use crate::ids::DAMPING_FIELD;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Damping Field: Players can't untap more than one artifact during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAMPING_FIELD, "Damping Field", "{2}{W}").with_ability(
        Ability::Static(StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            max: 1,
        }),
    )
}
