use crate::ids::WINTER_ORB;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Winter Orb: As long as this artifact is untapped, players can't untap more than one land during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WINTER_ORB, "Winter Orb", "{2}").with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        // Rule 502.3.
        StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            max: 1,
        },
    ))
}
