use crate::ids::STATIC_ORB;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Static Orb: As long as this artifact is untapped, players can't untap more than two permanents during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STATIC_ORB, "Static Orb", "{3}").with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        // Rule 502.3.
        StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::permanent(),
            max: 2,
        },
    ))
}
