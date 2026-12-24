use crate::helpers::*;
use crate::ids::RELIC_RUNNER;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Relic Runner: This creature can't be blocked if you've cast a historic spell this turn. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIC_RUNNER,
        "Relic Runner",
        "{1}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(self_static(
        Condition::Happened {
            event: EventFilter::new(EventKind::SpellCast)
                .by(Who::You)
                .object(ObjectFilter::spell().historic()),
            window: Window::ThisTurn,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
