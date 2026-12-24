use crate::ids::SPITTING_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spitting Sliver: All Sliver creatures have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_SLIVER,
        "Spitting Sliver",
        "{4}{B}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Keyword::FirstStrike,
    ))
}
