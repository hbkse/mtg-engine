use crate::ids::SKYSHROUD_CONDOR;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Condor: Cast this spell only if you've cast another spell this turn.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_CONDOR,
        "Skyshroud Condor",
        "{1}{U}",
        &["Bird"],
        2,
        2,
    )
    .with_ability(Ability::CastOnly(Condition::Happened {
        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
        window: Window::ThisTurn,
    }))
    .with_keywords(&[Keyword::Flying])
}
