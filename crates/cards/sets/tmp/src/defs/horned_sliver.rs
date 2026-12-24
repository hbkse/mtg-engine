use crate::ids::HORNED_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Horned Sliver: All Sliver creatures have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNED_SLIVER, "Horned Sliver", "{2}{G}", &["Sliver"], 2, 2)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::Trample,
        ))
}
