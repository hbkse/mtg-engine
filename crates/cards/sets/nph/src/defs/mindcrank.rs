use crate::ids::MINDCRANK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mindcrank: Whenever an opponent loses life, that player mills that many cards. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDCRANK, "Mindcrank", "{2}").with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::Opponent),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever an opponent loses life, that player mills that many cards. (Damage causes loss of life.)"),
    )
}
