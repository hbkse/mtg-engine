use crate::helpers::*;
use crate::ids::DUSK_LEGION_ZEALOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Dusk Legion Zealot: When this creature enters, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSK_LEGION_ZEALOT,
        "Dusk Legion Zealot",
        "{1}{B}",
        &["Vampire", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
}
