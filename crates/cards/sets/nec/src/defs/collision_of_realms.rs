use crate::helpers::*;
use crate::ids::COLLISION_OF_REALMS;
use mtg_engine_core::Name;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Condition, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Collision of Realms: Each player shuffles all creatures they own into their library. Each player who shuffled a nontoken creature into their library this way reveals cards from the top of their library until they reveal a creature card, then puts that card onto the battlefield and the rest on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    let owned = || ObjectFilter::creature().owned_by(ControllerFilter::ThatPlayer);
    let each_player = |effect| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(effect),
    };
    CardDefinition::sorcery(COLLISION_OF_REALMS, "Collision of Realms", "{6}{R}").spell(
        vec![],
        Effect::seq(vec![
            // A player who owns no creatures shuffles too (rule 701.24d).
            each_player(Effect::when(
                Condition::Not(Box::new(one_exists(owned()))),
                Effect::Shuffle {
                    player: PlayerRef::ThatPlayer,
                },
            )),
            // All of them at once, each into its owner's library (rule
            // 400.3), and those libraries are shuffled.
            Effect::when(
                one_exists(ObjectFilter::creature()),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::creature()),
                    position: LibraryPosition::Shuffled,
                },
            ),
            // Each player who shuffled a nontoken creature reveals; nothing
            // moves until everyone has (ruling).
            each_player(Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Library)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .token(false)
                                .owned_by(ControllerFilter::ThatPlayer),
                        ),
                    window: Window::ThisResolution,
                },
                Effect::seq(vec![
                    Effect::RevealUntil {
                        player: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        count: None,
                        choose: None,
                    }
                    .joining("found"),
                    // What every player so far has revealed.
                    Effect::call(
                        "revealed",
                        Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Library)
                                .for_any_player()
                                .any_of(vec![
                                    ObjectFilter::in_zone(FilterZone::Library)
                                        .for_any_player()
                                        .among(Objects::named("revealed")),
                                    ObjectFilter::in_zone(FilterZone::Library)
                                        .for_any_player()
                                        .among(Objects::Called(Name::ALL_REVEALED)),
                                ]),
                        ),
                    ),
                ]),
            )),
            // The creature cards enter at the same time.
            Effect::PutOntoBattlefield {
                what: Objects::named("found"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Library)
                        .for_any_player()
                        .among(Objects::named("revealed"))
                        .other_than(Objects::named("found")),
                ),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
