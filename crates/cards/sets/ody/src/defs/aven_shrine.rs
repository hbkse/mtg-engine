use crate::helpers::*;
use crate::ids::AVEN_SHRINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aven Shrine: Whenever a player casts a spell, that player gains X life, where X is the number of cards in all graveyards with the same name as that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AVEN_SHRINE, "Aven Shrine", "{1}{W}{W}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::GainLife { player: PlayerRef::Triggering, amount: same_named_in_graveyards() }).with_text("Whenever a player casts a spell, that player gains X life, where X is the number of cards in all graveyards with the same name as that spell."))
}
