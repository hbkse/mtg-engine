use crate::helpers::*;
use crate::ids::BELLOWING_SADDLEBRUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Bellowing Saddlebrute: Raid — When this creature enters, you lose 4 life unless you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_SADDLEBRUTE,
        "Bellowing Saddlebrute",
        "{3}{B}",
        &["Orc", "Warrior"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(Condition::you_attacked_this_turn())),
            lose(4, PlayerRef::Controller),
        ))
        .with_text(
            "Raid — When this creature enters, you lose 4 life unless you attacked this turn.",
        ),
    )
}
