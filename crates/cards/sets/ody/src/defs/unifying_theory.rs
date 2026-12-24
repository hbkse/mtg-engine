use crate::helpers::*;
use crate::ids::UNIFYING_THEORY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Unifying Theory: Whenever a player casts a spell, that player may pay {2}. If the player does, they draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNIFYING_THEORY, "Unifying Theory", "{1}{U}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::PayOrElse { payer: PlayerRef::Triggering, cost: mana_to_pay("{2}"), then: Some(Box::new(Effect::DrawCards { player: PlayerRef::Triggering, count: Amount::Fixed(1) })), otherwise: None }).with_text("Whenever a player casts a spell, that player may pay {2}. If the player does, they draw a card."))
}
