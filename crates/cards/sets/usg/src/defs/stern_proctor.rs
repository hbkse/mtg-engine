use crate::helpers::*;
use crate::ids::STERN_PROCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stern Proctor: When this creature enters, return target artifact or enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERN_PROCTOR,
        "Stern Proctor",
        "{U}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, return target artifact or enchantment to its owner's hand.",
        ),
    )
}
