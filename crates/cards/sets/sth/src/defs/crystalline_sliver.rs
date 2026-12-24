use crate::ids::CRYSTALLINE_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crystalline Sliver: All Slivers have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTALLINE_SLIVER,
        "Crystalline Sliver",
        "{W}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Sliver"),
        Keyword::Shroud,
    ))
}
