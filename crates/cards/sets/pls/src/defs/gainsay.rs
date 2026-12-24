use crate::ids::GAINSAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gainsay: Counter target blue spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GAINSAY, "Gainsay", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().color(Color::Blue))],
        Effect::counter(0),
    )
}
