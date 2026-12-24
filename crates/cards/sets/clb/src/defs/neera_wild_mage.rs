use crate::helpers::*;
use crate::ids::NEERA_WILD_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Neera, Wild Mage: Whenever you cast a spell, you may put it on the bottom of its owner's library. If you do, reveal cards from the top of your library until you reveal a nonland card. You may cast that card without paying its mana cost. Then put all revealed cards not cast this way on the bottom of your library in a random order. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEERA_WILD_MAGE,
        "Neera, Wild Mage",
        "{4}{U}{R}",
        &["Human", "Elf", "Shaman"],
        2,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            may(Effect::seq(vec![
                // Rules 118.11-12: "if you do" asks whether the spell was
                // there to put, not where it went (one cast with flashback
                // is exiled, a copy ceases to exist).
                Effect::call(
                    "it",
                    Objects::Matching(
                        ObjectFilter::spell().with(Predicate::Is(Objects::Triggering)),
                    ),
                ),
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::Bottom,
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("it"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        // Rule 701.20a: the revealed cards stay where they
                        // are until the end.
                        Effect::RevealUntil {
                            player: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                            destination: CardDestination::Stay,
                            rest: RestDestination::Stay,
                            count: None,
                            choose: None,
                        }
                        .named("revealed"),
                        Effect::may_cast(Objects::named("revealed"), true),
                        // A card cast this way has left the library (400.7).
                        Effect::PutIntoLibrary {
                            what: Objects::named("all revealed"),
                            position: LibraryPosition::BottomInRandomOrder,
                        },
                    ]),
                ),
            ])),
        )
        .with_text("Whenever you cast a spell, you may put it on the bottom of its owner's library. If you do, reveal cards from the top of your library until you reveal a nonland card. You may cast that card without paying its mana cost. Then put all revealed cards not cast this way on the bottom of your library in a random order. This ability triggers only once each turn."),
    )
}
