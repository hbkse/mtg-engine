use crate::helpers::*;
use crate::ids::MINDCULLING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mindculling: You draw two cards and target opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINDCULLING, "Mindculling", "{5}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![Effect::draw(2), discard_for(2, PlayerRef::Target(0))]),
    )
}
