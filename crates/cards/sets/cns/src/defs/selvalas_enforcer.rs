use crate::helpers::*;
use crate::ids::SELVALAS_ENFORCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Selvala's Enforcer: Parley — When this creature enters, each player reveals the top card of their library. For each nonland card revealed this way, put a +1/+1 counter on this creature. Then each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELVALAS_ENFORCER,
        "Selvala's Enforcer",
        "{3}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(parley(|nonland| Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: nonland,
        }))
        .with_text("Parley — When this creature enters, each player reveals the top card of their library. For each nonland card revealed this way, put a +1/+1 counter on this creature. Then each player draws a card."),
    )
}
