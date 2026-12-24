use crate::helpers::*;
use crate::ids::DREAD_REAPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Dread Reaper: Flying
// When this creature enters, you lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD_REAPER,
        "Dread Reaper",
        "{3}{B}{B}{B}",
        &["Horror"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            lose(5, PlayerRef::Controller),
        )
        .with_text("When this creature enters, you lose 5 life."),
    )
}
