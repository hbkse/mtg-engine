use crate::helpers::*;
use crate::ids::VAPOR_SNAG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vapor Snag: Return target creature to its owner's hand. Its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAPOR_SNAG, "Vapor Snag", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            lose(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
