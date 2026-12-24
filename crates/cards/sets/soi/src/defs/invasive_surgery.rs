use crate::helpers::*;
use crate::ids::INVASIVE_SURGERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Invasive Surgery: Counter target sorcery spell.
// Delirium — If there are four or more card types among cards in your graveyard, search the graveyard, hand, and library of that spell's controller for any number of cards with the same name as that spell, exile those cards, then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVASIVE_SURGERY, "Invasive Surgery", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Sorcery),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            // Checked after the counter: the countered spell is in its
            // owner's graveyard and counts.
            Effect::when(
                delirium(),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        ]),
    )
}
