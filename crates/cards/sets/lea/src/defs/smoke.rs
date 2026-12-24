use crate::ids::SMOKE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Smoke: Players can't untap more than one creature during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SMOKE, "Smoke", "{R}{R}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::creature(),
            max: 1,
        }))
}
