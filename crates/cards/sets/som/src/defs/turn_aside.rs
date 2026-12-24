use crate::ids::TURN_ASIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Turn Aside: Counter target spell that targets a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_ASIDE, "Turn Aside", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
        )],
        Effect::counter(0),
    )
}
