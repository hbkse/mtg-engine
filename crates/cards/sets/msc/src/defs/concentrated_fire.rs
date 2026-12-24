use crate::ids::CONCENTRATED_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Concentrated Fire: Concentrated Fire deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONCENTRATED_FIRE, "Concentrated Fire", "{3}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
