use crate::ids::WARLEADERS_HELIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Warleader's Helix: Warleader's Helix deals 4 damage to any target and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARLEADERS_HELIX, "Warleader's Helix", "{2}{R}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
    )
}
