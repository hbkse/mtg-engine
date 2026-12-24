use crate::ids::ERTAIS_TRICKERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ertai's Trickery: Counter target spell if it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ERTAIS_TRICKERY, "Ertai's Trickery", "{U}").spell(
        vec![TargetSpec::spell()],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().with(Predicate::Kicked),
            },
            Effect::counter(0),
        ),
    )
}
