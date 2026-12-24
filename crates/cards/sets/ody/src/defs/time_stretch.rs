use crate::ids::TIME_STRETCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Time Stretch: Target player takes two extra turns after this one.
pub fn card() -> CardDefinition {
    let extra_turn = || Effect::ExtraTurn {
        player: PlayerRef::Target(0),
        rules: vec![],
    };
    CardDefinition::sorcery(TIME_STRETCH, "Time Stretch", "{8}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![extra_turn(), extra_turn()]),
    )
}
