use crate::helpers::*;
use crate::ids::ACROBATIC_CHEERLEADER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Acrobatic Cheerleader: Survival — At the beginning of your second main phase, if this creature is tapped, put a flying counter on it. This ability triggers only once.
// Rule 603.2: "triggers only once" is for this object; an untapped second
// main phase (the intervening "if" false) doesn't use it up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACROBATIC_CHEERLEADER,
        "Acrobatic Cheerleader",
        "{1}{W}",
        &["Human", "Survivor"],
        2,
        2,
    )
    .with_ability(
        survival(
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Named("flying".into()),
                count: Amount::Fixed(1),
            },
            "Survival — At the beginning of your second main phase, if this creature is tapped, put a flying counter on it. This ability triggers only once.",
        )
        .triggers_only_once(),
    )
}
