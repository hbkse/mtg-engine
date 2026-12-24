use crate::ids::MINOR_MISSTEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Minor Misstep: Counter target spell with mana value 1 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MINOR_MISSTEP, "Minor Misstep", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(1))],
        Effect::counter(0),
    )
}
