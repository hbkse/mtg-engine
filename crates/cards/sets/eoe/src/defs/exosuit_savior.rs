use crate::ids::EXOSUIT_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Exosuit Savior: Flying
// When this creature enters, return up to one other target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXOSUIT_SAVIOR,
        "Exosuit Savior",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent().you_control().other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one other target permanent you control to its owner's hand."),
    )
}
