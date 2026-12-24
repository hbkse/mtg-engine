use crate::helpers::*;
use crate::ids::TREETOP_FREEDOM_FIGHTERS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Treetop Freedom Fighters: Haste
// When this creature enters, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_FREEDOM_FIGHTERS,
        "Treetop Freedom Fighters",
        "{2}{R}",
        &["Human", "Rebel", "Ally"],
        2,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(create_ally(1))
            .with_text("When this creature enters, create a 1/1 white Ally creature token."),
    )
}
