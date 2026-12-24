use crate::helpers::*;
use crate::ids::RO_LAREN_DOUBLE_AGENT;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ro Laren, Double Agent: Seek out — Whenever you draw your second card each turn, Ro Laren deals 2 damage to each opponent.
// {1}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RO_LAREN_DOUBLE_AGENT, "Ro Laren, Double Agent", "{2}{R}", &["Bajoran", "Rogue", "Officer"], 3, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                damage_each_opponent(2),
            )
            .with_text("Seek out — Whenever you draw your second card each turn, Ro Laren deals 2 damage to each opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Discard a card: Draw a card."),
        )
}
