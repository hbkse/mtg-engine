use crate::helpers::*;
use crate::ids::PEEMA_AETHER_SEER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Peema Aether-Seer: When this creature enters, you get an amount of {E} (energy counters) equal to the greatest power among creatures you control.
// Pay {E}{E}{E}: Target creature blocks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEEMA_AETHER_SEER,
        "Peema Aether-Seer",
        "{3}{G}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(
            PlayerRef::Controller,
            Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestPower,
            },
        ))
        .with_text("When this creature enters, you get an amount of {E} (energy counters) equal to the greatest power among creatures you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(3)],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
        )
        .with_text("Pay {E}{E}{E}: Target creature blocks this turn if able."),
    )
}
