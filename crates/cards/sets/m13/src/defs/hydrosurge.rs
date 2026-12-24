use crate::ids::HYDROSURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hydrosurge: Target creature gets -5/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HYDROSURGE, "Hydrosurge", "{U}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, 0))
}
