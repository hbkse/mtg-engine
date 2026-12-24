use crate::ids::TALON_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Talon Sliver: All Sliver creatures have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TALON_SLIVER, "Talon Sliver", "{1}{W}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::FirstStrike,
        ))
}
