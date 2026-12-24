use crate::ids::DARK_DEED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dark Deed: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_DEED, "Dark Deed", "{1}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
