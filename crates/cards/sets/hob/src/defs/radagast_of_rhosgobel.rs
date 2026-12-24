use crate::ids::RADAGAST_OF_RHOSGOBEL;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Radagast of Rhosgobel: The first creature spell you cast each turn costs {2} less to cast and can be cast as though it had flash.
pub fn card() -> CardDefinition {
    // Until you've cast a creature spell this turn, the next one you cast
    // is the first (rule 601.2i: a spell becomes cast only once its costs
    // are paid, so the one being cast isn't counted yet).
    let none_cast_yet = || {
        Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
            Who::You,
            ObjectFilter::spell().with_type(Creature),
        ))))
    };
    CardDefinition::creature(
        RADAGAST_OF_RHOSGOBEL,
        "Radagast of Rhosgobel",
        "{2}{G}{G}",
        &["Avatar", "Wizard"],
        2,
        5,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        none_cast_yet(),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(Creature),
            amount: 2,
            per: None,
        },
    ))
    .with_ability(Ability::as_long_as(
        none_cast_yet(),
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::in_zone(FilterZone::Any).with_type(Creature),
        },
    ))
}
