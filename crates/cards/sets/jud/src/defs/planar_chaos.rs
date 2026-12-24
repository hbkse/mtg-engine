use crate::ids::PLANAR_CHAOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Planar Chaos: At the beginning of your upkeep, flip a coin. If you lose the flip, sacrifice this enchantment.
// Whenever a player casts a spell, that player flips a coin. If they lose the flip, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PLANAR_CHAOS, "Planar Chaos", "{2}{R}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::flip_coin(None, Some(Effect::sacrifice(Objects::This)))).with_text("At the beginning of your upkeep, flip a coin. If you lose the flip, sacrifice this enchantment."))
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::FlipCoin { player: PlayerRef::Triggering, won: None, lost: Some(Box::new(Effect::counter(Objects::Triggering))) }).with_text("Whenever a player casts a spell, that player flips a coin. If they lose the flip, counter that spell."))
}
