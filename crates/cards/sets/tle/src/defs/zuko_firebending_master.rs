use crate::helpers::*;
use crate::ids::ZUKO_FIREBENDING_MASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zuko, Firebending Master: First strike
// Firebending X, where X is the number of experience counters you have. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)
// Whenever you cast a spell during combat, you get an experience counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUKO_FIREBENDING_MASTER,
        "Zuko, Firebending Master",
        "{1}{R}",
        &["Human", "Noble", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::firebending_x(Amount::experience(
        PlayerRef::Controller,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(ObjectFilter::spell())),
                condition: Condition::DuringCombat {
                    before_blockers: false,
                },
            },
            vec![],
            Effect::experience(PlayerRef::Controller, 1),
        )
        .with_text("Whenever you cast a spell during combat, you get an experience counter."),
    )
}
