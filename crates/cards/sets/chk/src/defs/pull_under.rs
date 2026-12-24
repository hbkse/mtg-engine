use crate::ids::PULL_UNDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pull Under: Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULL_UNDER, "Pull Under", "{5}{B}")
        .with_subtypes(&["Arcane"])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, -5))
}
