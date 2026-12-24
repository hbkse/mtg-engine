use crate::ids::LASH_OF_MALICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lash of Malice: Target creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LASH_OF_MALICE, "Lash of Malice", "{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, -2))
}
