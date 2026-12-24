use crate::ids::PHYTOBURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Phytoburst: Target creature gets +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHYTOBURST, "Phytoburst", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 5, 5))
}
