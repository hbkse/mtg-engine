use crate::ids::MANIC_VANDAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Manic Vandal: When this creature enters, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANIC_VANDAL,
        "Manic Vandal",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact."),
    )
}
