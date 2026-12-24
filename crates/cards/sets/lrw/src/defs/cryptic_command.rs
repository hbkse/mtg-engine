use crate::helpers::*;
use crate::ids::CRYPTIC_COMMAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cryptic Command: Choose two —
// • Counter target spell.
// • Return target permanent to its owner's hand.
// • Tap all creatures your opponents control.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRYPTIC_COMMAND, "Cryptic Command", "{1}{U}{U}{U}").modal_choose(
        2,
        false,
        vec![
            (vec![TargetSpec::spell()], Effect::counter(0)),
            (
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![],
                Effect::Tap(Objects::Matching(opponents_creatures())),
            ),
            (vec![], Effect::draw(1)),
        ],
    )
}
