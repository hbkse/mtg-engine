use crate::ids::DISPEL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dispel: Counter target instant spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPEL, "Dispel", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Instant),
        )],
        Effect::counter(0),
    )
}
