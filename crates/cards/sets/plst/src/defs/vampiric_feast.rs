use crate::ids::VAMPIRIC_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Vampiric Feast: Vampiric Feast deals 4 damage to any target and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VAMPIRIC_FEAST, "Vampiric Feast", "{5}{B}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
    )
}
