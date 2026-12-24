use crate::helpers::*;
use crate::ids::MERCILESS_JAVELINEER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Merciless Javelineer: {2}, Discard a card: Put a -1/-1 counter on target creature. That creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCILESS_JAVELINEER,
        "Merciless Javelineer",
        "{2}{B}{R}",
        &["Minotaur", "Warrior"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            ]),
        )
        .with_text("{2}, Discard a card: Put a -1/-1 counter on target creature. That creature can't block this turn."),
    )
}
