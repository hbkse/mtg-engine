use crate::helpers::*;
use crate::ids::UNHINGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Unhinge: Target player discards a card.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNHINGE, "Unhinge", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![discard_for(1, PlayerRef::Target(0)), Effect::draw(1)]),
    )
}
