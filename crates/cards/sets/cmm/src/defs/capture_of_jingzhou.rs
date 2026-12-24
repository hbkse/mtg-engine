use crate::ids::CAPTURE_OF_JINGZHOU;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Capture of Jingzhou: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAPTURE_OF_JINGZHOU, "Capture of Jingzhou", "{3}{U}{U}").spell(
        vec![],
        Effect::ExtraTurn {
            player: PlayerRef::Controller,
            rules: vec![],
        },
    )
}
