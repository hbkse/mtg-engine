use crate::ids::DOUBLE_NEGATIVE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Double Negative: Counter up to two target spells.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOUBLE_NEGATIVE, "Double Negative", "{U}{U}{R}").spell(
        vec![
            TargetSpec::spell().up_to(Amount::Fixed(1)),
            TargetSpec::spell()
                .up_to(Amount::Fixed(1))
                .different_from_target(0),
        ],
        Effect::seq(vec![Effect::counter(0), Effect::counter(1)]),
    )
}
