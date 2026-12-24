use crate::helpers::*;
use crate::ids::STATUTE_OF_DENIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Statute of Denial: Counter target spell. If you control a blue creature, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STATUTE_OF_DENIAL, "Statute of Denial", "{2}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::when(
                you_control_one(ObjectFilter::creature().color(Color::Blue).you_control()),
                loot(),
            ),
        ]),
    )
}
