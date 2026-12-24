use crate::helpers::*;
use crate::ids::STEADFAST_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steadfast Sentry: Vigilance (Attacking doesn't cause this creature to tap.)
// When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_SENTRY,
        "Steadfast Sentry",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
