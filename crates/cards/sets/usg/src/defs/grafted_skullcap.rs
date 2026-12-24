use crate::ids::GRAFTED_SKULLCAP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Grafted Skullcap: At the beginning of your draw step, draw an additional card.
// At the beginning of your end step, discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRAFTED_SKULLCAP, "Grafted Skullcap", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your draw step, draw an additional card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
            )
            .with_text("At the beginning of your end step, discard your hand."),
        )
}
