use crate::ids::BLOOD_FEUD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Feud: Target creature fights another target creature. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_FEUD, "Blood Feud", "{4}{R}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
