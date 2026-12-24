use crate::ids::MUTAGENIC_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mutagenic Growth: ({G/P} can be paid with either {G} or 2 life.)
// Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUTAGENIC_GROWTH, "Mutagenic Growth", "{G/P}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
