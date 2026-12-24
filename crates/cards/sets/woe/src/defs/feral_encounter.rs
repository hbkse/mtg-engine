use crate::helpers::*;
use crate::ids::FERAL_ENCOUNTER;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayUntil, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Feral Encounter: Look at the top five cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card this turn. At the beginning of the next combat phase this turn, target creature you control deals damage equal to its power to up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FERAL_ENCOUNTER, "Feral Encounter", "{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            Effect::MayPlay {
                what: Objects::named("taken"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: Default::default(),
            },
            // Rule 603.7: a delayed trigger with its own targets, chosen as
            // it triggers (603.3d); it ends with the turn.
            Effect::delayed_targeting(
                DelayedAt::NextTime(Box::new(Trigger::step_begins(
                    Step::BeginningOfCombat,
                    Who::Any,
                ))),
                vec![
                    TargetSpec::object(creatures_you_control()),
                    TargetSpec::object(opponents_creature()).optional(),
                ],
                deals_its(0, 1, Quantity::Power),
            )
            .this_turn(),
        ]),
    )
}
