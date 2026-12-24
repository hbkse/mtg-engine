use crate::ids::LOST_HOURS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Lost Hours: Target player reveals their hand. You choose a nonland card from it. That player puts that card into their library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LOST_HOURS, "Lost Hours", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 701.20a: shown to everyone, whoever is targeted.
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by(ControllerFilter::TargetPlayer(0)),
            )),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // Rule 401.7: third from the top (the bottom if shorter).
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::NthFromTop(3),
            },
        ]),
    )
}
