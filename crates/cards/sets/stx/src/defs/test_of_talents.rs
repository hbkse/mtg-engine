use crate::ids::TEST_OF_TALENTS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Test of Talents: Counter target instant or sorcery spell. Search its controller's graveyard, hand, and library for any number of cards with the same name as that spell and exile them. That player shuffles, then draws a card for each card exiled from their hand this way.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "exiled from their hand this way".
    let from_hand = Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Hand)
            .to(FilterZone::Exile),
        window: Window::ThisResolution,
    };
    CardDefinition::instant(TEST_OF_TALENTS, "Test of Talents", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        )],
        Effect::seq(vec![
            Effect::counter(0),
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
            Effect::DrawCards {
                player: PlayerRef::ControllerOfTarget(0),
                count: from_hand,
            },
        ]),
    )
}
