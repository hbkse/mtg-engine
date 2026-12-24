use crate::ids::AVARICIOUS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Avaricious Dragon: Flying
// At the beginning of your draw step, draw an additional card.
// At the beginning of your end step, discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVARICIOUS_DRAGON,
        "Avaricious Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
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
