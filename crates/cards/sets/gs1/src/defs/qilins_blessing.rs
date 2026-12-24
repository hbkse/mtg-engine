use crate::ids::QILINS_BLESSING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Qilin's Blessing: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QILINS_BLESSING, "Qilin's Blessing", "{W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
