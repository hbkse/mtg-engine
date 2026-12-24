use crate::helpers::*;
use crate::ids::AGENT_PHIL_COULSON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Agent Phil Coulson: Vigilance
// {T}: Put a +1/+1 counter on each other Hero you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_PHIL_COULSON,
        "Agent Phil Coulson",
        "{1}{W}",
        &["Human", "Spy", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Hero")
                    .you_control()
                    .other(),
            )),
        )
        .with_text("{T}: Put a +1/+1 counter on each other Hero you control."),
    )
}
