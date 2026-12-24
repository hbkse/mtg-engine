use crate::ids::ENGULFING_ERUPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Engulfing Eruption: Engulfing Eruption deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENGULFING_ERUPTION, "Engulfing Eruption", "{2}{R}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
