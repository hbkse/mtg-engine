use crate::ids::TIDESPOUT_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidespout Tyrant: Flying
// Whenever you cast a spell, return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDESPOUT_TYRANT,
        "Tidespout Tyrant",
        "{5}{U}{U}{U}",
        &["Djinn"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever you cast a spell, return target permanent to its owner's hand."),
    )
}
