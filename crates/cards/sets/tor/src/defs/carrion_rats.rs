use crate::helpers::*;
use crate::ids::CARRION_RATS;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Carrion Rats: Whenever this creature attacks or blocks, any player may exile a card from their graveyard. If a player does, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_RATS, "Carrion Rats", "{B}", &["Rat"], 2, 1)
    .with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }]), vec![], Effect::AnyPlayerMayPay { cost: exiling_cards(PlayerRef::ThatPlayer, ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer), 1), then: Some(Box::new(Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage))), otherwise: None }).with_text("Whenever this creature attacks or blocks, any player may exile a card from their graveyard. If a player does, this creature assigns no combat damage this turn."))
}
