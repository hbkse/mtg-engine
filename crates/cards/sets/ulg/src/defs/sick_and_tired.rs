use crate::ids::SICK_AND_TIRED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sick and Tired: Two target creatures each get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SICK_AND_TIRED, "Sick and Tired", "{2}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::pump(Objects::EachTarget, -1, -1),
    )
}
