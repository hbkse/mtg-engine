use crate::ids::PIRANHA_FLY;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Piranha Fly: Flying
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIRANHA_FLY,
        "Piranha Fly",
        "{1}{U}",
        &["Fish", "Insect"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::enters_tapped())
}
