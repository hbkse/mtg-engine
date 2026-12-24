use crate::ids::COUNTERBORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Counterbore: Counter target spell. Search its controller's graveyard, hand, and library for all cards with the same name as that spell and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let same_name = || ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0);
    CardDefinition::instant(COUNTERBORE, "Counterbore", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 701.23b: a public zone (the graveyard) must be searched
            // for every card; finding them in the hand and library is
            // optional.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::GraveyardOf(PlayerRef::ControllerOfTarget(0)),
                filter: same_name(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                    CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                ]),
                filter: same_name(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
