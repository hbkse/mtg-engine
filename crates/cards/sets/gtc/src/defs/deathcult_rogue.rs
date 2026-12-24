use crate::ids::DEATHCULT_ROGUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Deathcult Rogue: This creature can't be blocked except by Rogues.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHCULT_ROGUE,
        "Deathcult Rogue",
        "{1}{U/B}{U/B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Rogue")),
    }))
}
