use crate::ids::DEMONS_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Demon's Grasp: Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONS_GRASP, "Demon's Grasp", "{4}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, -5))
}
