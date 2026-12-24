use crate::ids::AEGIS_OF_THE_HEAVENS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Aegis of the Heavens: Target creature gets +1/+7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AEGIS_OF_THE_HEAVENS, "Aegis of the Heavens", "{1}{W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 1, 7))
}
