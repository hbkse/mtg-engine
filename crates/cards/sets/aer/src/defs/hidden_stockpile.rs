use crate::helpers::*;
use crate::ids::HIDDEN_STOCKPILE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hidden Stockpile: Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token.
// {1}, Sacrifice a creature: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_STOCKPILE, "Hidden Stockpile", "{W}{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                revolt(),
                vec![],
                Effect::create_tokens(token("aer", token_ids::SERVO), 1),
            )
            .with_text("Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::scry(1),
            )
            .with_text("{1}, Sacrifice a creature: Scry 1."),
        )
}
