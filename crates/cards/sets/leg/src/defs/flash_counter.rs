use crate::ids::FLASH_COUNTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flash Counter: Counter target instant spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH_COUNTER, "Flash Counter", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Instant),
        )],
        Effect::counter(0),
    )
}
