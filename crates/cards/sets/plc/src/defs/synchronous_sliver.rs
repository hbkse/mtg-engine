use crate::ids::SYNCHRONOUS_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Synchronous Sliver: All Sliver creatures have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNCHRONOUS_SLIVER,
        "Synchronous Sliver",
        "{4}{U}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Keyword::Vigilance,
    ))
}
