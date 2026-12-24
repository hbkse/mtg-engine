use crate::ids::IROH_FIREBENDING_INSTRUCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Iroh, Firebending Instructor: Whenever Iroh attacks, attacking creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROH_FIREBENDING_INSTRUCTOR,
        "Iroh, Firebending Instructor",
        "{2}{R}",
        &["Human", "Noble", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().attacking()),
                1,
                1,
            ),
        )
        .with_text("Whenever Iroh attacks, attacking creatures get +1/+1 until end of turn."),
    )
}
