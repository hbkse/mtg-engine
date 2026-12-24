use crate::ids::INKFATHOM_INFILTRATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Inkfathom Infiltrator: This creature can't block and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INKFATHOM_INFILTRATOR,
        "Inkfathom Infiltrator",
        "{U/B}{U/B}",
        &["Merfolk", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
