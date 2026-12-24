use crate::helpers::*;
use crate::ids::OATH_OF_LIM_DUL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Oath of Lim-Dûl: Whenever you lose life, for each 1 life you lost, sacrifice a permanent other than this enchantment unless you discard a card. (Damage dealt to you causes you to lose life.)
// {B}{B}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_LIM_DUL,"Oath of Lim-Dûl","{3}{B}")
.with_ability(Ability::triggered(Trigger::loses_life(Who::You), vec![], Effect::Repeat { times: Amount::EventAmount, effect: Box::new(Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Discard { count: 1 }, then: None, otherwise: Some(Box::new(Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent().other(), count: Amount::Fixed(1) })) }) }).with_text("Whenever you lose life, for each 1 life you lost, sacrifice a permanent other than this enchantment unless you discard a card."))
.with_ability(Ability::activated(vec![mana("{B}{B}")], vec![], Effect::draw(1)).with_text("{B}{B}: Draw a card."))
}
