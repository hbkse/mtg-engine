use crate::ids::FRAZZLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Frazzle: Counter target nonblue spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRAZZLE, "Frazzle", "{3}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().not_color(Color::Blue),
        )],
        Effect::counter(0),
    )
}
