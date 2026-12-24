use crate::ids::FLOW_OF_MAGGOTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flow of Maggots: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// This creature can't be blocked by non-Wall creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOW_OF_MAGGOTS,
        "Flow of Maggots",
        "{2}{B}",
        &["Insect"],
        2,
        2,
    )
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall")),
    }))
}
