use crate::helpers::*;
use crate::ids::COMMANDER_GREVEN_IL_VEC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Commander Greven il-Vec: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// When Commander Greven il-Vec enters, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMANDER_GREVEN_IL_VEC,
        "Commander Greven il-Vec",
        "{3}{B}{B}{B}",
        &["Phyrexian", "Human", "Warrior"],
        7,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When Commander Greven il-Vec enters, sacrifice a creature."),
    )
}
