use crate::helpers::*;
use crate::ids::PEDANTIC_LEARNING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pedantic Learning: Whenever a land card is put into your graveyard from your library, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PEDANTIC_LEARNING, "Pedantic Learning", "{U}{U}")
    .with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land).you_own(), FilterZone::Library), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{1}"), then: Some(Box::new(Effect::draw(1))), otherwise: None }).with_text("Whenever a land card is put into your graveyard from your library, you may pay {1}. If you do, draw a card."))
}
