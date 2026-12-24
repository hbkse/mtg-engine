use crate::ids::TELEPATHIC_SPIES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Telepathic Spies: When this creature enters, look at target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TELEPATHIC_SPIES,
        "Telepathic Spies",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature enters, look at target opponent's hand."),
    )
}
