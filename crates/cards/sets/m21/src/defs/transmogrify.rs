use crate::ids::TRANSMOGRIFY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transmogrify: Exile target creature. That creature's controller reveals cards from the top of their library until they reveal a creature card. That player puts that card onto the battlefield, then shuffles the rest into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANSMOGRIFY, "Transmogrify", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 701.20a: the revealed cards never left the library, so
            // shuffling it puts the rest back in.
            Effect::RevealUntil {
                player: PlayerRef::ControllerOfTarget(0),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: None,
                choose: None,
            },
        ]),
    )
}
