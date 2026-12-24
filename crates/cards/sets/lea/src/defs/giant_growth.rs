use crate::ids::GIANT_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Giant Growth: Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIANT_GROWTH, "Giant Growth", "{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
}
