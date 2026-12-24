use crate::ids::BAR_THE_GATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bar the Gate: Counter target creature or planeswalker spell. Venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BAR_THE_GATE, "Bar the Gate", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .with_type(CardType::Planeswalker),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::venture()]),
    )
}
