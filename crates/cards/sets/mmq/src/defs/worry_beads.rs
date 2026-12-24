use crate::ids::WORRY_BEADS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Worry Beads: At the beginning of each player's upkeep, that player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WORRY_BEADS, "Worry Beads", "{3}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's upkeep, that player mills a card."),
    )
}
