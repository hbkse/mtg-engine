use crate::helpers::*;
use crate::ids::GLIMPSE_OF_TOMORROW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glimpse of Tomorrow: Suspend 3—{R}{R}
// Shuffle all permanents you own into your library, then reveal that many cards from the top of your library. Put all non-Aura permanent cards revealed this way onto the battlefield, then do the same for Aura cards, then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let revealed = || permanent_card(FilterZone::Library).among(Objects::named("revealed"));
    let put = |cards| Effect::PutOntoBattlefield {
        what: Objects::Matching(cards),
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    // No mana cost (rules 202.1b, 118.6): cast through suspend; its color
    // comes from its color indicator (204).
    CardDefinition::sorcery(GLIMPSE_OF_TOMORROW, "Glimpse of Tomorrow", "")
        .with_color_indicator(&[Color::Red])
        .spell(
            vec![],
            Effect::seq(vec![
                // Whoever controls them (108.3).
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::permanent().you_own()),
                    position: LibraryPosition::Shuffled,
                },
                // "That many": the permanents shuffled away (tokens
                // included), wherever they went (rulings).
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .with(EventPredicate::From(FilterZone::Battlefield))
                            .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
                        window: Window::ThisResolution,
                    }),
                })
                .named("revealed"),
                put(revealed().not_subtype("Aura")),
                // Rule 303.4f: each can enchant what's there by now, not an
                // Aura entering with it.
                put(revealed().subtype("Aura")),
                // What's left in the library: an Aura with nothing to
                // enchant too (303.4g).
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_library().among(Objects::named("revealed")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .suspend(3, "{R}{R}")
}
