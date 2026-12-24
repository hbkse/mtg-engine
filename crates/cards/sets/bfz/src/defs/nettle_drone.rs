use crate::helpers::*;
use crate::ids::NETTLE_DRONE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nettle Drone: Devoid (This card has no color.)
// {T}: This creature deals 1 damage to each opponent.
// Whenever you cast a colorless spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTLE_DRONE,
        "Nettle Drone",
        "{2}{R}",
        &["Eldrazi", "Drone"],
        3,
        1,
    )
    .devoid()
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().colorless()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a colorless spell, untap this creature."),
    )
}
