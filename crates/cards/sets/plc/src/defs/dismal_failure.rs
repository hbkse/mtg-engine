use crate::helpers::*;
use crate::ids::DISMAL_FAILURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dismal Failure: Counter target spell. Its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISMAL_FAILURE, "Dismal Failure", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            discard_for(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
