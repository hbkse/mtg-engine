use crate::ids::HALT_ORDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Halt Order: Counter target artifact spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HALT_ORDER, "Halt Order", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
