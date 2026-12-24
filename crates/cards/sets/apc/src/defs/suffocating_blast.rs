use crate::ids::SUFFOCATING_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Suffocating Blast: Counter target spell and Suffocating Blast deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUFFOCATING_BLAST, "Suffocating Blast", "{1}{U}{U}{R}").spell(
        vec![TargetSpec::spell(), TargetSpec::creature()],
        Effect::seq(vec![Effect::counter(0), Effect::damage(3, 1)]),
    )
}
