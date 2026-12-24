use crate::ids::WU_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Wu Scout: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// When this creature enters, look at target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WU_SCOUT,
        "Wu Scout",
        "{1}{U}",
        &["Human", "Soldier", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature enters, look at target opponent's hand."),
    )
}
