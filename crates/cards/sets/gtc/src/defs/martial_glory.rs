use crate::ids::MARTIAL_GLORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Martial Glory: Target creature gets +3/+0 until end of turn.
// Target creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARTIAL_GLORY, "Martial Glory", "{R}{W}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature()).separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, 3, 0), Effect::pump(1, 0, 3)]),
    )
}
