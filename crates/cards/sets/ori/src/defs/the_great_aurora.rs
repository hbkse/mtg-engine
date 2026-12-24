use crate::ids::THE_GREAT_AURORA;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// The Great Aurora: Each player shuffles all cards from their hand and all permanents they own into their library, then draws that many cards. Each player may put any number of land cards from their hand onto the battlefield. Exile The Great Aurora.
pub fn card() -> CardDefinition {
    let that_players =
        || ObjectFilter::in_zone(FilterZone::Any).owned_by(ControllerFilter::ThatPlayer);
    CardDefinition::sorcery(THE_GREAT_AURORA, "The Great Aurora", "{6}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 400.3: each into its owner's library, then shuffled.
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand(),
                    ObjectFilter::permanent(),
                ])),
                position: LibraryPosition::Shuffled,
            },
            // "That many": the cards and permanents (tokens included) each
            // player owned that went into a library this way (608.2c).
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .with(EventPredicate::To(FilterZone::Library))
                            .object(that_players()),
                        window: Window::ThisResolution,
                    },
                }),
            },
            // Rule 101.4: each player chooses in turn, then they all enter
            // at once.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand()
                        .with_type(Land)
                        .owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            // Rule 608.2n.
            Effect::exile(Objects::This),
        ]),
    )
}
