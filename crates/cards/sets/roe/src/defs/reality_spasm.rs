use crate::ids::REALITY_SPASM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reality Spasm: Choose one —
// • Tap X target permanents.
// • Untap X target permanents.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_SPASM, "Reality Spasm", "{X}{U}{U}").modal(vec![
        (
            vec![TargetSpec::permanent().exactly(Amount::X)],
            Effect::Tap(Objects::EachTarget),
        ),
        (
            vec![TargetSpec::permanent().exactly(Amount::X)],
            Effect::Untap(Objects::EachTarget),
        ),
    ])
}
