use crate::ids::HOWLING_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Howling Fury: Target creature gets +4/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOWLING_FURY, "Howling Fury", "{2}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 0))
}
