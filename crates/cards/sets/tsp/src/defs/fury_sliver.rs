use crate::ids::FURY_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fury Sliver: All Sliver creatures have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FURY_SLIVER, "Fury Sliver", "{5}{R}", &["Sliver"], 3, 3).with_ability(
        Ability::grant(ObjectFilter::creature().subtype("Sliver"), DoubleStrike),
    )
}
