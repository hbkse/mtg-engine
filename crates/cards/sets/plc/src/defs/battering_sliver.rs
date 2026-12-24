use crate::ids::BATTERING_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Battering Sliver: All Sliver creatures have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTERING_SLIVER,
        "Battering Sliver",
        "{5}{R}",
        &["Sliver"],
        4,
        4,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Keyword::Trample,
    ))
}
