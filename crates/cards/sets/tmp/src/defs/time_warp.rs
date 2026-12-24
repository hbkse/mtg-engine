use crate::ids::TIME_WARP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Time Warp: Target player takes an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_WARP, "Time Warp", "{3}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ExtraTurn {
            player: PlayerRef::Target(0),
            rules: vec![],
        },
    )
}
