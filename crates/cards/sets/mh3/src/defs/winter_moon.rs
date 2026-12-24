use crate::ids::WINTER_MOON;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Winter Moon: Players can't untap more than one nonbasic land during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WINTER_MOON, "Winter Moon", "{2}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
            max: 1,
        }))
}
