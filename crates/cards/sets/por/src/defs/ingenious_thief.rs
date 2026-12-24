use crate::ids::INGENIOUS_THIEF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Ingenious Thief: Flying
// When this creature enters, look at target player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGENIOUS_THIEF,
        "Ingenious Thief",
        "{1}{U}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature enters, look at target player's hand."),
    )
}
