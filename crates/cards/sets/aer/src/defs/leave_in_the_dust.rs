use crate::helpers::*;
use crate::ids::LEAVE_IN_THE_DUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leave in the Dust: Return target nonland permanent to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAVE_IN_THE_DUST, "Leave in the Dust", "{3}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
