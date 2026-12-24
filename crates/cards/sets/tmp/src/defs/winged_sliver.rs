use crate::ids::WINGED_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Winged Sliver: All Sliver creatures have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINGED_SLIVER, "Winged Sliver", "{1}{U}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::Flying,
        ))
}
