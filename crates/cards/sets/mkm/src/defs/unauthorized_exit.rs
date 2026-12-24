use crate::helpers::nonland_permanent;
use crate::ids::UNAUTHORIZED_EXIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unauthorized Exit: Return target nonland permanent to its owner's hand. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNAUTHORIZED_EXIT, "Unauthorized Exit", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::surveil(1),
        ]),
    )
}
