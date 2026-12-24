use crate::ids::DISPERSAL_TECHNICIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dispersal Technician: When this creature enters, you may return target artifact to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISPERSAL_TECHNICIAN,
        "Dispersal Technician",
        "{4}{U}",
        &["Vedalken", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may return target artifact to its owner's hand.",
        ),
    )
}
