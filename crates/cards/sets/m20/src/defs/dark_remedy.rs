use crate::ids::DARK_REMEDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dark Remedy: Target creature gets +1/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_REMEDY, "Dark Remedy", "{1}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 1, 3))
}
