use crate::helpers::*;
use crate::ids::SNEAK_ATTACK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Sneak Attack: {R}: You may put a creature card from your hand onto the battlefield. That creature gains haste. Sacrifice the creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SNEAK_ATTACK, "Sneak Attack", "{3}{R}")
// Rule 701.21a: you can't sacrifice what you don't control.
.with_ability(Ability::activated(vec![mana("{R}")], vec![], Effect::seq(vec![Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().with_type(CardType::Creature), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }.named("taken"), gains_keyword_indefinitely(Objects::named("taken"), Keyword::Haste), at_next_end_step(Effect::sacrifice(Objects::named("taken")))])).with_text("{R}: You may put a creature card from your hand onto the battlefield. That creature gains haste. Sacrifice the creature at the beginning of the next end step."))
}
