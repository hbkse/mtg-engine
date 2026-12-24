use crate::ids::ROAMING_GHOSTLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roaming Ghostlight: Flying
// When this creature enters, return up to one target non-Spirit creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROAMING_GHOSTLIGHT,
        "Roaming Ghostlight",
        "{3}{U}{U}",
        &["Spirit"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Spirit")).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, return up to one target non-Spirit creature to its owner's hand.",
        ),
    )
}
