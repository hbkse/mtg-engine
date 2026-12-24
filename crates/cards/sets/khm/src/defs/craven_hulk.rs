use crate::ids::CRAVEN_HULK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Craven Hulk: This creature can't block alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAVEN_HULK,
        "Craven Hulk",
        "{3}{R}",
        &["Giant", "Coward"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockUnlessOthersBlock {
            at_least: 1,
            others: ObjectFilter::creature(),
        },
    }))
}
