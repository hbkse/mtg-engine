use crate::ids::PSYCHOTIC_FURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psychotic Fury: Target multicolored creature gains double strike until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHOTIC_FURY, "Psychotic Fury", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().multicolored())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            Effect::draw(1),
        ]),
    )
}
