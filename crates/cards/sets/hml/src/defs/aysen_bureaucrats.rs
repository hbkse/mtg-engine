use crate::ids::AYSEN_BUREAUCRATS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aysen Bureaucrats: {T}: Tap target creature with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AYSEN_BUREAUCRATS,
        "Aysen Bureaucrats",
        "{1}{W}",
        &["Human", "Advisor"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature with power 2 or less."),
    )
}
