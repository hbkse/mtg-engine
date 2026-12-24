use crate::ids::VIASHINO_SANDSTALKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Viashino Sandstalker: Haste. At the beginning of the end step, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SANDSTALKER,
        "Viashino Sandstalker",
        "{1}{R}{R}",
        &["Lizard", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of the end step, return this creature to its owner's hand."),
    )
}
