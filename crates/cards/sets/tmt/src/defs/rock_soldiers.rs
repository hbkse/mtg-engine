use crate::ids::ROCK_SOLDIERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rock Soldiers: When this creature enters, destroy up to one target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCK_SOLDIERS,
        "Rock Soldiers",
        "{3}{R}",
        &["Elemental", "Soldier"],
        4,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(Artifact)
                        .not_type(Creature),
                )
                .optional(),
            ],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy up to one target noncreature artifact."),
    )
}
