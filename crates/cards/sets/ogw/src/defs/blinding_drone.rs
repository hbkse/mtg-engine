use crate::helpers::*;
use crate::ids::BLINDING_DRONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blinding Drone: Devoid (This card has no color.)
// {C}, {T}: Tap target creature. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLINDING_DRONE,
        "Blinding Drone",
        "{1}{U}",
        &["Eldrazi", "Drone"],
        1,
        3,
    )
    .devoid()
    .with_ability(
        Ability::activated(
            vec![mana("{C}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{C}, {T}: Tap target creature. ({C} represents colorless mana.)"),
    )
}
