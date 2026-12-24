use crate::ids::DONATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Donate: Target player gains control of target permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DONATE, "Donate", "{2}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(ObjectFilter::permanent().you_control()),
        ],
        Effect::GainControl {
            what: Objects::Target(1),
            player: PlayerRef::Target(0),
            until_end_of_turn: false,
        },
    )
}
