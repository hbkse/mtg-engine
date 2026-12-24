use crate::helpers::*;
use crate::ids::THE_MADCAP_JESTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// The Madcap Jester: Whenever The Madcap Jester attacks, each opponent exiles the top card of their library.
// Whenever a spell or ability you control causes one or more cards to be exiled from an opponent's library, you may play those cards until the end of your next turn. Mana of any type can be spent to cast spells this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MADCAP_JESTER,
        "The Madcap Jester",
        "{1}{U}{B}{R}",
        &["Clown", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::EachOpponent,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("Whenever The Madcap Jester attacks, each opponent exiles the top card of their library."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the cards exiled together, which are `Name::GROUP`. A library's cards are its owner's (400.3).
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Exile)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any).owned_by(ControllerFilter::Opponent),
                    )
                    .with(EventPredicate::CauseControlledBy(Who::You)),
            ),
            vec![],
            Effect::MayPlay {
                what: Objects::named("them"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
        )
        .with_text("Whenever a spell or ability you control causes one or more cards to be exiled from an opponent's library, you may play those cards until the end of your next turn. Mana of any type can be spent to cast spells this way."),
    )
}
