use crate::helpers::*;
use crate::ids::CRYSTAL_CHIMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crystal Chimes: {3}, {T}, Sacrifice this artifact: Return all enchantment cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYSTAL_CHIMES, "Crystal Chimes", "{3}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_graveyard().with_type(CardType::Enchantment).you_own()))).with_text("{3}, {T}, Sacrifice this artifact: Return all enchantment cards from your graveyard to your hand."))
}
