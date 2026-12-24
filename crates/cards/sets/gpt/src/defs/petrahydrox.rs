use crate::ids::PETRAHYDROX;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Petrahydrox: ({U/R} can be paid with either {U} or {R}.)
// When this creature becomes the target of a spell or ability, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PETRAHYDROX,
        "Petrahydrox",
        "{3}{U/R}",
        &["Weird"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, return this creature to its owner's hand."),
    )
}
