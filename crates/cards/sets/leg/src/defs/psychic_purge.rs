use crate::helpers::*;
use crate::ids::PSYCHIC_PURGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Psychic Purge: Psychic Purge deals 1 damage to any target.
// When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_PURGE, "Psychic Purge", "{U}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                vec![],
                lose(5, PlayerRef::EachOpponent),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life."),
        )
}
