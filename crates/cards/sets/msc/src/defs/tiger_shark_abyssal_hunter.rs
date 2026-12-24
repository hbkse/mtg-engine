use crate::helpers::*;
use crate::ids::TIGER_SHARK_ABYSSAL_HUNTER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tiger Shark, Abyssal Hunter: Whenever Tiger Shark enters or attacks, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// {4}{U/B}: Tiger Shark can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIGER_SHARK_ABYSSAL_HUNTER,
        "Tiger Shark, Abyssal Hunter",
        "{2}{U/B}{U/B}",
        &["Shark", "Human", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever Tiger Shark enters or attacks, he connives."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{U/B}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{4}{U/B}: Tiger Shark can't be blocked this turn."),
    )
}
