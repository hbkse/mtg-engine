use crate::ids::MABELS_METTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mabel's Mettle: Target creature gets +2/+2 until end of turn. Up to one other target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MABELS_METTLE, "Mabel's Mettle", "{1}{W}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().optional()],
        Effect::seq(vec![Effect::pump(0, 2, 2), Effect::pump(1, 1, 1)]),
    )
}
