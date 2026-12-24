use crate::helpers::*;
use crate::ids::GUIDING_VOICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Guiding Voice: Put a +1/+1 counter on target creature.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GUIDING_VOICE, "Guiding Voice", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![plus_one_counter(Objects::Target(0)), Effect::learn()]),
    )
}
