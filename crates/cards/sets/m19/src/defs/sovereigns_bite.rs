use crate::helpers::*;
use crate::ids::SOVEREIGNS_BITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sovereign's Bite: Target player loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOVEREIGNS_BITE, "Sovereign's Bite", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
    )
}
