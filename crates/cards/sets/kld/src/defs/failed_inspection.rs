use crate::helpers::*;
use crate::ids::FAILED_INSPECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Failed Inspection: Counter target spell. Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAILED_INSPECTION, "Failed Inspection", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), draw_then_discard(1, 1)]),
    )
}
