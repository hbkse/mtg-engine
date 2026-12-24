use crate::helpers::*;
use crate::ids::HOWLING_BANSHEE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Howling Banshee: Flying
// When this creature enters, each player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLING_BANSHEE,
        "Howling Banshee",
        "{2}{B}{B}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(lose(3, PlayerRef::EachPlayer))
            .with_text("When this creature enters, each player loses 3 life."),
    )
}
