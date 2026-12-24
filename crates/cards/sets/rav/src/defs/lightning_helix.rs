use crate::ids::LIGHTNING_HELIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightning Helix: Lightning Helix deals 3 damage to any target and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_HELIX, "Lightning Helix", "{R}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
    )
}
