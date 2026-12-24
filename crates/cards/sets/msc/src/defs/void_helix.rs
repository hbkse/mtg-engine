use crate::ids::VOID_HELIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Void Helix: Void Helix deals 5 damage to any target and you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOID_HELIX, "Void Helix", "{4}{B}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(5, 0), Effect::gain_life(5)]),
    )
}
