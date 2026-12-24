use crate::helpers::*;
use crate::ids::JADED_RESPONSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Jaded Response: Counter target spell if it shares a color with a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JADED_RESPONSE, "Jaded Response", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().shares(SharedQuality::Color, creatures_you_control()),
            },
            Effect::counter(0),
        ),
    )
}
