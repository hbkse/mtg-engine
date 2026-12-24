use crate::ids::THOUGHTBIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Thoughtbind: Counter target spell with mana value 4 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHTBIND, "Thoughtbind", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(4))],
        Effect::counter(0),
    )
}
