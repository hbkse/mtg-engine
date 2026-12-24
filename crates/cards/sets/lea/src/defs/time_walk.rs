use crate::ids::TIME_WALK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Time Walk: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_WALK, "Time Walk", "{1}{U}").spell(
        vec![],
        Effect::ExtraTurn {
            player: PlayerRef::Controller,
            rules: vec![],
        },
    )
}
