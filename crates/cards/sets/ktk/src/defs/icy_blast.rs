use crate::helpers::*;
use crate::ids::ICY_BLAST;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Icy Blast: Tap X target creatures.
// Ferocious — If you control a creature with power 4 or greater, those creatures don't untap during their controllers' next untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ICY_BLAST, "Icy Blast", "{X}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::when(
                ferocious(),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ),
        ]),
    )
}
