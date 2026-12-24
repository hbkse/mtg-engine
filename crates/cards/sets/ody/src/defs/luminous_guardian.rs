use crate::helpers::*;
use crate::ids::LUMINOUS_GUARDIAN;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Luminous Guardian: {W}: This creature gets +0/+1 until end of turn.
// {2}: This creature can block an additional creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMINOUS_GUARDIAN,
        "Luminous Guardian",
        "{3}{W}",
        &["Human", "Nomad"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::block_additional(1)),
        )
        .with_text("{2}: This creature can block an additional creature this turn."),
    )
}
