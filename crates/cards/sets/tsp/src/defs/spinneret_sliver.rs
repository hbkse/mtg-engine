use crate::ids::SPINNERET_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spinneret Sliver: All Sliver creatures have reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINNERET_SLIVER,
        "Spinneret Sliver",
        "{1}{G}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Reach,
    ))
}
