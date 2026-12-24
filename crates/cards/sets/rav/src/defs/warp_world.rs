use crate::helpers::*;
use crate::ids::WARP_WORLD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Warp World: Each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. Each player puts all artifact, creature, and land cards revealed this way onto the battlefield, then does the same for enchantment cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library.
pub fn card() -> CardDefinition {
    let revealed = || {
        ObjectFilter::in_zone(FilterZone::Library)
            .for_any_player()
            .among(Objects::named("revealed"))
    };
    // Each player puts their own, all at once.
    let put = |cards| {
        Effect::performed_by(
            PlayerRef::EachPlayer,
            Effect::PutOntoBattlefield {
                what: Objects::Matching(cards),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
    };
    CardDefinition::sorcery(WARP_WORLD, "Warp World", "{5}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 400.3: each into its owner's library, then shuffled.
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::permanent()),
                position: LibraryPosition::Shuffled,
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                // "That many": the permanents (tokens included) each player
                // owned (608.2c), wherever they went (ruling).
                effect: Box::new(
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .with(EventPredicate::From(FilterZone::Battlefield))
                                .object(
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .owned_by(ControllerFilter::ThatPlayer),
                                ),
                            window: Window::ThisResolution,
                        }),
                    })
                    .joining("revealed"),
                ),
            },
            put(revealed().any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])),
            // Rule 303.4f: an Aura among them can enchant what's there by
            // now, not an enchantment entering with it.
            put(revealed().with_type(CardType::Enchantment)),
            // What's left in the library, in the order each owner likes
            // (ruling).
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::performed_by(
                    PlayerRef::ThatPlayer,
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(revealed().owned_by(ControllerFilter::ThatPlayer)),
                        position: LibraryPosition::BottomInAnyOrder,
                    },
                )),
            },
        ]),
    )
}
