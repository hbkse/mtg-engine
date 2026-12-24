use crate::helpers::*;
use crate::ids::PLOW_THROUGH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plow Through: Choose one —
// • Target creature you control fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
// • Destroy target Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLOW_THROUGH, "Plow Through", "{G}").modal(vec![
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vehicle"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
