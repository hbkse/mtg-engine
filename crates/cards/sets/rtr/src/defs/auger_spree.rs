use crate::ids::AUGER_SPREE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Auger Spree: Target creature gets +4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AUGER_SPREE, "Auger Spree", "{1}{B}{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, -4))
}
