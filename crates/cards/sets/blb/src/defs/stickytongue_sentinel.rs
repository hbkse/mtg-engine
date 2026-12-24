use crate::ids::STICKYTONGUE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stickytongue Sentinel: Reach
// When this creature enters, return up to one other target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STICKYTONGUE_SENTINEL,
        "Stickytongue Sentinel",
        "{2}{G}",
        &["Frog", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one other target permanent you control to its owner's hand."),
    )
}
