use crate::helpers::*;
use crate::ids::CINDER_CRAWLER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cinder Crawler: {R}: This creature gets +1/+0 until end of turn. Activate only if this creature is blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDER_CRAWLER,
        "Cinder Crawler",
        "{1}{R}",
        &["Salamander"],
        1,
        2,
    )
    .with_ability(
        activated(
            vec![mana("{R}")],
            vec![],
            Effect::pump_self(1, 0),
            false,
            false,
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().with(Predicate::Blocked),
            }),
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn. Activate only if this creature is blocked."),
    )
}
