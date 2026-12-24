use crate::ids::TWO_HEADED_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Two-Headed Sliver: All Sliver creatures have menace. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_SLIVER,
        "Two-Headed Sliver",
        "{1}{R}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Menace,
    ))
}
