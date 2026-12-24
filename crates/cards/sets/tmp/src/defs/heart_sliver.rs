use crate::ids::HEART_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Heart Sliver: All Sliver creatures have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEART_SLIVER, "Heart Sliver", "{1}{R}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::Haste,
        ))
}
