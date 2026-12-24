use crate::ids::SHAPE_ANEW;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shape Anew: The controller of target artifact sacrifices it, then reveals cards from the top of their library until they reveal an artifact card. That player puts that card onto the battlefield, then shuffles all other cards revealed this way into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHAPE_ANEW, "Shape Anew", "{3}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::its_controller_sacrifices(Objects::Target(0)),
            // Rule 701.20a; "that player" is the artifact's controller as it
            // last existed (608.2h).
            Effect::RevealUntil {
                player: PlayerRef::ControllerOfTarget(0),
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: None,
                choose: None,
            },
        ]),
    )
}
