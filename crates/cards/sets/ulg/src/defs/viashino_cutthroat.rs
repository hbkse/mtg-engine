use crate::ids::VIASHINO_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Viashino Cutthroat: Haste
// At the beginning of the end step, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_CUTTHROAT,
        "Viashino Cutthroat",
        "{2}{R}{R}",
        &["Lizard"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of the end step, return this creature to its owner's hand."),
    )
}
