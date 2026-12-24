use crate::ids::CAPTAINS_DEFENSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captain's Defense: Target blocking creature gets +2/+2 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAPTAINS_DEFENSE, "Captain's Defense", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::draw(1)]),
    )
}
