use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::LESHRACS_SIGIL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Leshrac's Sigil: Whenever an opponent casts a green spell, you may pay {B}{B}. If you do, look at that player's hand and choose a card from it. The player discards that card.
// {B}{B}: Return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LESHRACS_SIGIL,"Leshrac's Sigil","{B}{B}")
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Green)), vec![], may_pay("{B}{B}", Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Triggering), filter: ObjectFilter::card_in_hand(), min: 1, max: 1, destination: CardDestination::Graveyard, rest: RestDestination::Stay, together: vec![] })).with_text("Whenever an opponent casts a green spell, you may pay {B}{B}. If you do, look at that player's hand and choose a card from it. The player discards that card."))
.with_ability(Ability::activated(vec![mana("{B}{B}")], vec![], Effect::ReturnToHand(Objects::This)).with_text("{B}{B}: Return this enchantment to its owner's hand."))
}
