use crate::helpers::*;
use crate::ids::HUNTING_GROUNDS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Hunting Grounds: Threshold — As long as there are seven or more cards in your graveyard, this enchantment has "Whenever an opponent casts a spell, you may put a creature card from your hand onto the battlefield."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HUNTING_GROUNDS, "Hunting Grounds", "{G}{W}")
    .with_ability(threshold_has(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell()), vec![], Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().with_type(CardType::Creature), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }).with_text("Whenever an opponent casts a spell, you may put a creature card from your hand onto the battlefield.")))
}
