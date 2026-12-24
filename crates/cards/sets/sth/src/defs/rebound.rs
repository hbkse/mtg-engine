use crate::ids::REBOUND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rebound: Change the target of target spell that targets only a player. The new target must be a player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBOUND, "Rebound", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targets_only_player(ControllerFilter::Any),
        )],
        Effect::change_target_to(0, TargetFilter::Player(ControllerFilter::Any)),
    )
}
