use crate::ids::LASH_OF_THE_WHIP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lash of the Whip: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LASH_OF_THE_WHIP, "Lash of the Whip", "{4}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
