use crate::ids::ELECTRIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Electrify: Electrify deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTRIFY, "Electrify", "{3}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
