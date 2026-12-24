use crate::ids::JHESSIAN_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Jhessian Infiltrator: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHESSIAN_INFILTRATOR,
        "Jhessian Infiltrator",
        "{G}{U}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
