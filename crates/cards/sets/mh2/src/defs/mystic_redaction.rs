use crate::ids::MYSTIC_REDACTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mystic Redaction: At the beginning of your upkeep, scry 1.
// Whenever you discard a card, each opponent mills two cards. (They put the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTIC_REDACTION, "Mystic Redaction", "{2}{U}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
                .with_text("At the beginning of your upkeep, scry 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("Whenever you discard a card, each opponent mills two cards."),
        )
}
