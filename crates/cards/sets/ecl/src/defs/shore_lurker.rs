use crate::ids::SHORE_LURKER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shore Lurker: Flying
// When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORE_LURKER,
        "Shore Lurker",
        "{3}{W}",
        &["Merfolk", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
}
