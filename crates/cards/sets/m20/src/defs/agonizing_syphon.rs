use crate::ids::AGONIZING_SYPHON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Agonizing Syphon: Agonizing Syphon deals 3 damage to any target and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGONIZING_SYPHON, "Agonizing Syphon", "{3}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
    )
}
