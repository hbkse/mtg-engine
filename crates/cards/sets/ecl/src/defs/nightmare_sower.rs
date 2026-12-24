use crate::helpers::*;
use crate::ids::NIGHTMARE_SOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nightmare Sower: Flying, lifelink
// Whenever you cast a spell during an opponent's turn, put a -1/-1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTMARE_SOWER,
        "Nightmare Sower",
        "{3}{B}",
        &["Faerie", "Assassin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        // Rule 603.2: "during an opponent's turn" is part of the trigger
        // event (two players: not your turn).
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever you cast a spell during an opponent's turn, put a -1/-1 counter on up to one target creature."),
    )
}
