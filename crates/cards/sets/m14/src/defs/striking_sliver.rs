use crate::ids::STRIKING_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Striking Sliver: Sliver creatures you control have first strike. (They deal combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRIKING_SLIVER, "Striking Sliver", "{R}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver").you_control(),
            Keyword::FirstStrike,
        ))
}
