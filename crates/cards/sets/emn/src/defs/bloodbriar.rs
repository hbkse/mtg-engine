use crate::helpers::*;
use crate::ids::BLOODBRIAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bloodbriar: Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBRIAR,
        "Bloodbriar",
        "{2}{G}",
        &["Plant", "Elemental"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).other()),
            ),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text(
            "Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.",
        ),
    )
}
