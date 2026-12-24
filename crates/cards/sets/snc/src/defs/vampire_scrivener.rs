use crate::ids::VAMPIRE_SCRIVENER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Vampire Scrivener: Flying
// Whenever you gain life during your turn, put a +1/+1 counter on this creature.
// Whenever you lose life during your turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_SCRIVENER,
        "Vampire Scrivener",
        "{4}{B}",
        &["Vampire", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::gains_life(Who::You, false)),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you gain life during your turn, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::loses_life(Who::You)),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you lose life during your turn, put a +1/+1 counter on this creature.",
        ),
    )
}
