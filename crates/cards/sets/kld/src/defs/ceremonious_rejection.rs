use crate::ids::CEREMONIOUS_REJECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ceremonious Rejection: Counter target colorless spell.
pub fn card() -> CardDefinition {
    // Rule 105.2c: a colorless object has no color.
    let colorless = Predicate::Not(Box::new(Predicate::Color(vec![
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ])));
    CardDefinition::instant(CEREMONIOUS_REJECTION, "Ceremonious Rejection", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().with(colorless))],
        Effect::counter(0),
    )
}
