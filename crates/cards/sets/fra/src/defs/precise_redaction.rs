use crate::ids::PRECISE_REDACTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Precise Redaction: Counter target white or black spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRECISE_REDACTION, "Precise Redaction", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .color(Color::White)
                .color(Color::Black),
        )],
        Effect::counter(0),
    )
}
