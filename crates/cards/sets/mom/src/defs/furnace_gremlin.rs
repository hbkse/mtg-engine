use crate::helpers::*;
use crate::ids::FURNACE_GREMLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Furnace Gremlin: {1}{R}: This creature gets +1/+0 until end of turn.
// When this creature dies, incubate X, where X is its power. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_GREMLIN,
        "Furnace Gremlin",
        "{1}{R}",
        &["Phyrexian", "Gremlin"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::when_dies(Effect::incubate(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }))
        .with_text("When this creature dies, incubate X, where X is its power."),
    )
}
