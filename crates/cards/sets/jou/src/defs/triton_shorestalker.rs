use crate::ids::TRITON_SHORESTALKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Triton Shorestalker: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRITON_SHORESTALKER,
        "Triton Shorestalker",
        "{U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
