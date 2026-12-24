use crate::ids::REBUFF_THE_WICKED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rebuff the Wicked: Counter target spell that targets a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBUFF_THE_WICKED, "Rebuff the Wicked", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
        )],
        Effect::counter(0),
    )
}
