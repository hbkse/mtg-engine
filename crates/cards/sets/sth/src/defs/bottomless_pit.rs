use crate::helpers::*;
use crate::ids::BOTTOMLESS_PIT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Bottomless Pit: At the beginning of each player's upkeep, that player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOTTOMLESS_PIT, "Bottomless Pit", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of each player's upkeep, that player discards a card at random.",
        ),
    )
}
