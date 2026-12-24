use crate::ids::TALAS_EXPLORER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Talas Explorer: Flying
// When this creature enters, look at target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_EXPLORER,
        "Talas Explorer",
        "{1}{U}",
        &["Human", "Pirate", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature enters, look at target opponent's hand."),
    )
}
