use crate::helpers::*;
use crate::ids::EUREKA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eureka: Starting with you, each player may put a permanent card from their hand onto the battlefield. Repeat this process until no one puts a card onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EUREKA, "Eureka", "{2}{G}{G}").spell(
        vec![],
        Effect::Process(Box::new(Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayerStartingWithYou,
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::ThatPlayer,
                    from: CardSource::HandOf(PlayerRef::ThatPlayer),
                    filter: permanent_card(FilterZone::Hand),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            },
            Effect::when(
                Condition::Happened {
                    event: EventFilter::enters(ObjectFilter::permanent()),
                    window: Window::ThisProcess,
                },
                Effect::RepeatProcess,
            ),
        ]))),
    )
}
