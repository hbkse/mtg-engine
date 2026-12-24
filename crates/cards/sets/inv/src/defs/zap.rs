use crate::ids::ZAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Zap: Zap deals 1 damage to any target.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZAP, "Zap", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::draw(1)]),
    )
}
