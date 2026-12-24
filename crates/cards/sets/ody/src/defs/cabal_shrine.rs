use crate::helpers::*;
use crate::ids::CABAL_SHRINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cabal Shrine: Whenever a player casts a spell, that player discards X cards, where X is the number of cards in all graveyards with the same name as that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CABAL_SHRINE, "Cabal Shrine", "{1}{B}{B}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::Discard { player: PlayerRef::Triggering, count: Some(same_named_in_graveyards()) }).with_text("Whenever a player casts a spell, that player discards X cards, where X is the number of cards in all graveyards with the same name as that spell."))
}
