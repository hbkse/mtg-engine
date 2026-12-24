use crate::helpers::*;
use crate::ids::GRIP_OF_AMNESIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Grip of Amnesia: Counter target spell unless its controller exiles all cards from their graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIP_OF_AMNESIA, "Grip of Amnesia", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            unless_paid(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::Perform {
                    effect: Box::new(Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ))),
                    payable: None,
                },
                Effect::counter(0),
            ),
            Effect::draw(1),
        ]),
    )
}
