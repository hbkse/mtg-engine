use crate::ids::HARMLESS_OFFERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Harmless Offering: Target opponent gains control of target permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARMLESS_OFFERING, "Harmless Offering", "{2}{R}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::permanent().you_control(),
        ],
        Effect::GainControl {
            what: Objects::Target(1),
            player: PlayerRef::Target(0),
            until_end_of_turn: false,
        },
    )
}
