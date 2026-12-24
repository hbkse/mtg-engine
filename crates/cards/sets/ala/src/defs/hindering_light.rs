use crate::ids::HINDERING_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hindering Light: Counter target spell that targets you or a permanent you control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HINDERING_LIGHT, "Hindering Light", "{W}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().any_of(vec![
            ObjectFilter::spell().targeting_player(ControllerFilter::You),
            ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
        ]))],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
