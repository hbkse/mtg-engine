use crate::helpers::*;
use crate::ids::WATERWIND_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Waterwind Scout: Flying
// When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERWIND_SCOUT,
        "Waterwind Scout",
        "{2}{U}",
        &["Merfolk", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(create_maps(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Map token."),
    )
}
