use crate::helpers::*;
use crate::ids::GOBLIN_PYROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::*;

// Goblin Pyromancer: When this creature enters, Goblin creatures get +3/+0 until end of turn.
// At the beginning of the end step, destroy all Goblins.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_PYROMANCER,
        "Goblin Pyromancer",
        "{3}{R}",
        &["Goblin", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::pump(
            Objects::Matching(creatures_of_type("Goblin")),
            3,
            0,
        ))
        .with_text("When this creature enters, Goblin creatures get +3/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::Destroy(Objects::Matching(of_type("Goblin"))),
        )
        .with_text("At the beginning of the end step, destroy all Goblins."),
    )
}
