use crate::helpers::*;
use crate::ids::MARKOV_DREADKNIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Markov Dreadknight: Flying
// {2}{B}, Discard a card: Put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_DREADKNIGHT,
        "Markov Dreadknight",
        "{3}{B}{B}",
        &["Vampire", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::DiscardCard],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("{2}{B}, Discard a card: Put two +1/+1 counters on this creature."),
    )
}
