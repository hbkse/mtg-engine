use crate::ids::MONSTROUS_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Monstrous Growth: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONSTROUS_GROWTH, "Monstrous Growth", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
