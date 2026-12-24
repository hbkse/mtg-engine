use crate::ids::PHARIKAS_CURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pharika's Cure: Pharika's Cure deals 2 damage to target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PHARIKAS_CURE, "Pharika's Cure", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
