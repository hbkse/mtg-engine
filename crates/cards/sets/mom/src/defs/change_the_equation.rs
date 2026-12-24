use crate::ids::CHANGE_THE_EQUATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Change the Equation: Choose one —
// • Counter target spell with mana value 2 or less.
// • Counter target red or green spell with mana value 6 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANGE_THE_EQUATION, "Change the Equation", "{1}{U}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(2))],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .color(Color::Red)
                    .color(Color::Green)
                    .max_mana_value(6),
            )],
            Effect::counter(0),
        ),
    ])
}
