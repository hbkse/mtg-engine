use crate::ids::REFLEX_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Reflex Sliver: All Sliver creatures have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REFLEX_SLIVER, "Reflex Sliver", "{3}{G}", &["Sliver"], 2, 2)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::Haste,
        ))
}
