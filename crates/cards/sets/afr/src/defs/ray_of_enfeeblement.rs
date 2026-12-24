use crate::ids::RAY_OF_ENFEEBLEMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ray of Enfeeblement: Target creature gets -4/-1 until end of turn. If that creature is white, it gets -4/-4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAY_OF_ENFEEBLEMENT, "Ray of Enfeeblement", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().color(Color::White),
            },
            Effect::pump(0, -4, -4),
            Effect::pump(0, -4, -1),
        ),
    )
}
