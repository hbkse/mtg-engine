use crate::ids::DUBIOUS_CHALLENGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dubious Challenge: Look at the top ten cards of your library, exile up to two creature cards from among them, then shuffle. Target opponent may choose one of the exiled cards and put it onto the battlefield under their control. Put the rest onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DUBIOUS_CHALLENGE, "Dubious Challenge", "{3}{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 2,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
            .named("taken"),
            // Rule 608.2d: the opponent chooses (or not) among the exiled
            // cards and controls the one they take.
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::Those(Objects::named("taken")),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            },
            Effect::put_onto_battlefield(Objects::ExiledWithThis),
        ]),
    )
}
