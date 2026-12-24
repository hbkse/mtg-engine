use crate::ids::SUDDEN_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sudden Strength: Target creature gets +3/+3 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_STRENGTH, "Sudden Strength", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 3, 3), Effect::draw(1)]),
    )
}
