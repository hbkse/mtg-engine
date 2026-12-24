use crate::ids::WILD_CELEBRANTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wild Celebrants: When this creature enters, you may destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_CELEBRANTS,
        "Wild Celebrants",
        "{3}{R}{R}",
        &["Satyr"],
        5,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target artifact."),
    )
}
