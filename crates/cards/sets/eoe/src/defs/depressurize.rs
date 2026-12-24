use crate::ids::DEPRESSURIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Depressurize: Target creature gets -3/-0 until end of turn. Then if that creature's power is 0 or less, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEPRESSURIZE, "Depressurize", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -3, 0),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Battlefield).max_power(0),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
        ]),
    )
}
