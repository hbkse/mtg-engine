use crate::helpers::*;
use crate::ids::OROCHI_SOUL_REAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Orochi Soul-Reaver: Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever one or more creatures you control deal combat damage to a player, create a Treasure token and manifest the top card of that player's library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROCHI_SOUL_REAVER,
        "Orochi Soul-Reaver",
        "{5}{B}",
        &["Snake", "Ninja", "Rogue"],
        5,
        4,
    )
    .with_ability(Ability::ninjutsu("{3}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("otc", token_ids::TREASURE), 1),
                // Rule 701.40a: under your control, whoever owns the card.
                Effect::manifest(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                }),
            ]),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Treasure token and manifest the top card of that player's library."),
    )
}
