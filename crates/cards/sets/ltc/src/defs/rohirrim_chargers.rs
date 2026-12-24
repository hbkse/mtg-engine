use crate::ids::ROHIRRIM_CHARGERS;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Rohirrim Chargers: You may exert this creature as it attacks. (It won't untap during your next untap step.)
// Whenever you exert a creature, reveal cards from the top of your library until you reveal an Equipment card. Put that card onto the battlefield attached to that creature, then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROHIRRIM_CHARGERS,
        "Rohirrim Chargers",
        "{2}{R}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::exert_as_it_attacks())
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().subtype("Equipment"),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("found"),
                // Rule 301.5e: an Equipment that can't be attached to it, or
                // a creature that's gone, leaves it unattached.
                Effect::PutOntoBattlefield {
                    what: Objects::named("found"),
                    owner_controls: false,
                    under: None,
                    attached_to: Some(Objects::Triggering),
                    tapped: false,
                    counters: vec![],
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library()
                            .among(Objects::Called(Name::ALL_REVEALED))
                            .other_than(Objects::named("found")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever you exert a creature, reveal cards from the top of your library until you reveal an Equipment card. Put that card onto the battlefield attached to that creature, then put the rest on the bottom of your library in a random order."),
    )
}
