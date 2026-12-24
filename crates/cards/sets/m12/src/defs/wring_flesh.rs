use crate::ids::WRING_FLESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wring Flesh: Target creature gets -3/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRING_FLESH, "Wring Flesh", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -1))
}
