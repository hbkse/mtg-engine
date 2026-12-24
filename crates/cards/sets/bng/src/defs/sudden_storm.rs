use crate::ids::SUDDEN_STORM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Storm: Tap up to two target creatures. Those creatures don't untap during their controllers' next untap steps. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_STORM, "Sudden Storm", "{3}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            Effect::scry(1),
        ]),
    )
}
