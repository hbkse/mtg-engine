use crate::ids::PRAETORS_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Praetor's Grasp: Search target opponent's library for a card and exile it face down. Then that player shuffles. You may play that card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRAETORS_GRASP, "Praetor's Grasp", "{1}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::in_zone(FilterZone::Library),
                min: 1,
                max: 1,
                destination: CardDestination::ExileFaceDown,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
            .named("taken"),
            Effect::MayPlay {
                what: Objects::named("taken"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]),
    )
}
