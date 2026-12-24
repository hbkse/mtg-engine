use crate::ids::DISMISS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dismiss: Counter target spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISMISS, "Dismiss", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
