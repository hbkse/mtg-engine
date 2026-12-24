use crate::ids::DISDAINFUL_STROKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disdainful Stroke: Counter target spell with mana value 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISDAINFUL_STROKE, "Disdainful Stroke", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().min_mana_value(4))],
        Effect::counter(0),
    )
}
