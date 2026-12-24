use crate::helpers::*;
use crate::ids::NANTUKO_SHRINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nantuko Shrine: Whenever a player casts a spell, that player creates X 1/1 green Squirrel creature tokens, where X is the number of cards in all graveyards with the same name as that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NANTUKO_SHRINE, "Nantuko Shrine", "{1}{G}{G}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::create_tokens_for(PlayerRef::Triggering, token("pcy", token_ids::SQUIRREL), same_named_in_graveyards())).with_text("Whenever a player casts a spell, that player creates X 1/1 green Squirrel creature tokens, where X is the number of cards in all graveyards with the same name as that spell."))
}
