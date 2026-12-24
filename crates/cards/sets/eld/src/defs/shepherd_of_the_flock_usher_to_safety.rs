use crate::ids::SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shepherd of the Flock:
// // Usher to Safety: Return target permanent you control to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY,
        "Shepherd of the Flock",
        "{1}{W}",
        &["Human", "Peasant"],
        3,
        1,
    )
    .with_adventure(
        CardDefinition::instant(
            SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY,
            "Usher to Safety",
            "{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
