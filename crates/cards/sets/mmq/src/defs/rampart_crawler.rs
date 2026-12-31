use crate::ids::RAMPART_CRAWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rampart Crawler: This creature can't be blocked by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPART_CRAWLER,
        "Rampart Crawler",
        "{B}",
        &["Lizard", "Mercenary"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
    }))
}
