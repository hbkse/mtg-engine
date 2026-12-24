use crate::helpers::*;
use crate::ids::KISHLA_SKIMMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;

// Kishla Skimmer: Flying
// Whenever a card leaves your graveyard during your turn, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KISHLA_SKIMMER, "Kishla Skimmer", "{G}{U}", &["Bird", "Scout"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::While {
                    trigger: Box::new(Trigger::On(card_leaves_your_graveyard())),
                    condition: Condition::YourTurn,
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a card leaves your graveyard during your turn, draw a card. This ability triggers only once each turn."),
        )
}
