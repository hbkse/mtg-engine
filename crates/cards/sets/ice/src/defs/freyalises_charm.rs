use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::FREYALISES_CHARM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Freyalise's Charm: Whenever an opponent casts a black spell, you may pay {G}{G}. If you do, you draw a card.
// {G}{G}: Return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FREYALISES_CHARM,"Freyalise's Charm","{G}{G}")
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Black)), vec![], may_pay("{G}{G}", Effect::draw(1))).with_text("Whenever an opponent casts a black spell, you may pay {G}{G}. If you do, you draw a card."))
.with_ability(Ability::activated(vec![mana("{G}{G}")], vec![], Effect::ReturnToHand(Objects::This)).with_text("{G}{G}: Return this enchantment to its owner's hand."))
}
