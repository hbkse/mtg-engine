use crate::helpers::*;
use crate::ids::SKYCLAVE_SHADOWCAT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Skyclave Shadowcat: {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCLAVE_SHADOWCAT,
        "Skyclave Shadowcat",
        "{3}{B}",
        &["Cat", "Horror"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it dies, draw a card."),
    )
}
