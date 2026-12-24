use crate::ids::PATHMAKER_INITIATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Pathmaker Initiate: {T}: Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATHMAKER_INITIATE,
        "Pathmaker Initiate",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}: Target creature with power 2 or less can't be blocked this turn."),
    )
}
