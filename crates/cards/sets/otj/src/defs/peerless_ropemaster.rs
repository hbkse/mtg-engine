use crate::ids::PEERLESS_ROPEMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peerless Ropemaster: When this creature enters, return up to one target tapped creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEERLESS_ROPEMASTER,
        "Peerless Ropemaster",
        "{4}{U}",
        &["Human", "Rogue"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one target tapped creature to its owner's hand."),
    )
}
