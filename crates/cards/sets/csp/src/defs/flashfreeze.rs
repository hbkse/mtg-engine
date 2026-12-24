use crate::ids::FLASHFREEZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flashfreeze: Counter target red or green spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASHFREEZE, "Flashfreeze", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().color(Color::Red).color(Color::Green),
        )],
        Effect::counter(0),
    )
}
