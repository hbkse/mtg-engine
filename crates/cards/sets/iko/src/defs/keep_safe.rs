use crate::ids::KEEP_SAFE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keep Safe: Counter target spell that targets a permanent you control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KEEP_SAFE, "Keep Safe", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
