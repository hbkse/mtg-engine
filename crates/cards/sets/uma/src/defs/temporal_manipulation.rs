use crate::ids::TEMPORAL_MANIPULATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Temporal Manipulation: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_MANIPULATION, "Temporal Manipulation", "{3}{U}{U}").spell(
        vec![],
        Effect::ExtraTurn {
            player: PlayerRef::Controller,
            rules: vec![],
        },
    )
}
