use crate::helpers::*;
use crate::ids::SCROLL_RACK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Scroll Rack: {1}, {T}: Exile any number of cards from your hand face down. Put that many cards from the top of your library into your hand. Then look at the exiled cards and put them on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_RACK, "Scroll Rack", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::ExileFaceDown,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("exiled"),
                Effect::ReturnToHand(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::named("exiled")),
                }),
                Effect::LookAt {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
                Effect::PutIntoLibrary {
                    what: Objects::named("exiled"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
        .with_text("{1}, {T}: Exile any number of cards from your hand face down. Put that many cards from the top of your library into your hand. Then look at the exiled cards and put them on top of your library in any order."),
    )
}
