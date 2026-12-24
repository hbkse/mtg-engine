use crate::ids::WRONG_TURN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Wrong Turn: Target opponent gains control of target creature. (If an attacking or blocking creature changes controllers, it's removed from combat.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRONG_TURN, "Wrong Turn", "{2}{U}").spell(
        vec![TargetSpec::opponent(), TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(1),
            player: PlayerRef::Target(0),
            until_end_of_turn: false,
        },
    )
}
