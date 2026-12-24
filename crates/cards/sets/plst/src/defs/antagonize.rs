use crate::ids::ANTAGONIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Antagonize: Target creature gets +4/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANTAGONIZE, "Antagonize", "{1}{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 3))
}
