use crate::ids::UMEZAWAS_CHARM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Umezawa's Charm: Choose one —
// • Target creature gets +2/+2 until end of turn.
// • Target creature gets -1/-1 until end of turn.
// • You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UMEZAWAS_CHARM, "Umezawa's Charm", "{1}{B}").modal(vec![
        (vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
        (vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
        (vec![], Effect::gain_life(2)),
    ])
}
