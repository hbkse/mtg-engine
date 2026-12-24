use crate::ids::CHAIN_TO_MEMORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Chain to Memory: Target creature gets -4/-0 until end of turn. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_TO_MEMORY, "Chain to Memory", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -4, 0), Effect::scry(2)]),
    )
}
