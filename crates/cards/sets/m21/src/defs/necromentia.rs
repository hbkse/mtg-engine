use crate::helpers::*;
use crate::ids::NECROMENTIA;
use crate::token_ids;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Necromentia: Choose a card name other than a basic land card name. Search target opponent's graveyard, hand, and library for any number of cards with that name and exile them. That player shuffles, then creates a 2/2 black Zombie creature token for each card exiled from their hand this way.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "exiled from their hand this way".
    let from_hand = Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Hand)
            .to(FilterZone::Exile),
        window: Window::ThisResolution,
    };
    CardDefinition::sorcery(NECROMENTIA, "Necromentia", "{1}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::NotBasicLandCardName),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::LibraryOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            Effect::CreateTokens {
                player: PlayerRef::Target(0),
                token: Box::new(token("m21", token_ids::ZOMBIE_2_2_BLACK)),
                count: from_hand,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
