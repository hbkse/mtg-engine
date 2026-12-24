use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_JAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Magus of the Jar: {T}, Sacrifice this creature: Each player exiles all cards from their hand face down and draws seven cards. At the beginning of the next end step, each player discards their hand and returns to their hand each card they exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_JAR,
        "Magus of the Jar",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                // Rule 406.3: face down.
                Effect::ExileFaceDown(Objects::Matching(ObjectFilter::card_in_hand())).named("exiled"),
                // Rule 603.7c: the delayed trigger remembers the cards
                // exiled this way.
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
                at_next_end_step(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachPlayer,
                        count: None,
                    },
                    // To their owners' hands (rule 400.3).
                    Effect::ReturnToHand(Objects::named("exiled")),
                ])),
            ]),
        )
        .with_text("{T}, Sacrifice this creature: Each player exiles all cards from their hand face down and draws seven cards. At the beginning of the next end step, each player discards their hand and returns to their hand each card they exiled this way."),
    )
}
